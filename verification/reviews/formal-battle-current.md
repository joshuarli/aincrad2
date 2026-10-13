# Current battle statement review

This fresh review covers BTL-01 through BTL-19, the nineteen current battle
contracts carrying a passing model-proof or instance-proof candidate. Every whole
public claim is **rejected for certification**. This means that the listed formal
results do not establish the complete current public claim; it does not mean that
Lean rejected those results. No approval certificate is issued, and no contract,
profile, source, registry, or evidence status is changed.

The reviewed meaning is the current `statement`, `profile`, `formal`, `depends`,
`assumptions`, `witnesses`, `negatives`, and `gaps` fields, together with the relevant
reference-v1 battle profile statements. Source review covered the transitive model
definitions in Battle Anatomy, Survival, Engine, Step, Admit, Fight, FightStep,
FightRun, FightEngine, FightInput, Theorems, FightTheorems, the listed weakened
source-loss witness, Information BattlePolicy and Choices, and the underlying
floor-division definition. All 85 distinct declarations in the nineteen `formal`
lists were inspected as actual elaborated types, including their hypotheses and
finite fixture definitions.

No prior reviews, native implementation, adapter implementation, implementation
evidence, historical reports, or other reviewers' conclusions were used to decide
these verdicts. An initial contract-structure discovery printed excluded metadata;
subsequent contract reads projected only the permitted fields, and that metadata
was not used as evidence. Profile statements were read as the public contract, not
as evidence that a native implementation satisfies it.

## What was checked

The parent supplied a read-only, freshly checked proof artifact with the same Lean
source and primary registry as the owned worktree's frozen model. The parent's
complete proof build, allowed-axiom audit, guards, and fresh kernel replay are a
separate proof-integrity gate. This reviewer did not run or independently qualify
those full gates, and their success is not a statement approval.

On that artifact, `lake env lean` checked the absolute owned scratch file
`.work/tmp/FormalBattleCurrent.lean` and four small `FormalBattleTypes*.lean` files.
All exited zero. The main file used explicit elaborated type printing for all 85
names and ordinary kernel `decide` for the new concrete controls and
counterexamples below. The smaller files allowed every type to be read without
output truncation. No private full Lake/Cargo build, native qualification run, or
release check was performed. These are finite model checks, not universal proofs
of the native engine.

## Domains and nonvacuity

The universal structural lemmas have ordinary, satisfiable premises: an in-range
part, a fighter with exactly the body's part count, and a part not yet Gone.
`referencePack` with `referenceActors` passes `admit`; the positive admission
branch is not empty. Conditional theorems about a successful selection, draw,
extraction, or clock lookup must still be connected to valid input and reachable
states when used to certify the whole public claim.

Some supplied witnesses fail that connection. The following concrete statements
were independently checked:

```lean
admit (bodyPack neckBody (some 1)) [] =
  some (.body .invalidTagReference)
admit (bodyPack twoHeads (some 1)) [] =
  some (.body .invalidTagReference)
admit fracturePack [] = some (.body .invalidTagReference)
admit referencePack referenceActors = none
```

`bodyPack` has an empty tag table, while the neck and two-headed fixtures name
tags and the two-headed fixture names a survival tag. This does not invalidate
the propositions about those bodies. It does mean that `forest_is_accepted`,
`neck_loss_takes_the_head`, `two_heads_witness`, and `fracture_not_on_vine` are not
accepted-pack witnesses merely because their names or comments suggest acceptance.
The forest witness checks `BodyDef.wellFormed`, not `Pack.bodyFault` or `admit`.
Replacing a fixture with a valid one would require a new checked witness; it cannot
be inferred by this review.

The reference profile excludes regrowth, replacement, non-tree anatomy, richer
survival thresholds, per-child loss triggers, and an engine loot policy. Those are
explicit domain exclusions, not missing proofs silently supplied by assumption.
By contrast, an unsupported multi-part hit-location draw or wound-variant draw is
not a proof over the full profile's ordinary authored choices. The two-standing-side
assumption of the anatomy tranche excludes terminal outcomes; it cannot certify
terminal settlement or death ordering. The fight tranche's reduced natural-weapon
scope does not create proofs for its omitted contact, control, resource, or payload
semantics. The sensory offer theorem assumes an already-permitted request; proving
its builder respects the policy remains a separate obligation.

## Whole-claim verdicts

### BTL-01 — rejected: admission is only a modeled subset

The two `wellFormed_*` theorems establish parent range and a bounded ancestor walk.
`cycle_is_refused` and `forest_is_accepted` are finite body fixtures. The two
`Pack.*_none_implies_references_valid` theorems establish modeled tag, tissue,
survival-tag, capacity, contribution, and slot checks, and
`admit_requires_body_fault_clear` connects admission to that subset.
`body_table_references_are_checked` supplies both admitted and refused controls.
These are useful, inhabited results. `PartDef` and `Pack.bodyFault` do not express
permitted attachment classes or the full survival/capability well-formedness rules,
equipment-definition validity, capacity totals, and checked contact arithmetic
covered by the public claim. Forest-only acceptance cannot certify the whole claim.

### BTL-02 — rejected: subtree proof does not establish survival recomputation

`hangsFrom_mem_below` and `setCondition_gone_subtree` universally establish the
bounded attachment-subtree loss under explicit size/range/live-part premises.
`below_shuffled_order` and `neck_loss_takes_the_head` are finite controls; the
latter concludes only three conditions. `setCondition` forces parts Gone, drops
gear, and refreshes capabilities/anatomy; it does not itself invoke `survivalLost`
or settle the fighter. Callers perform separate settle passes. No listed theorem
composes subtree removal with the required survival decision, and the public
profile's child-event and recomputation behavior is not fully represented. The
full conjunction cannot be approved from the condition-only theorem and fixture.

### BTL-03 — rejected: the anatomical predicate is not the full survival rule

`partLost_grouped`, `grouped_part_ignores_vital_tag`,
`partLost_group_member_standing`, and `partLost_ordinary` correctly describe the
group-first predicate, including the observed grouped-vital early return.
`survivalLost_mono` preserves a loss when Gone conditions increase. The two-headed
and construct witnesses are finite predicate evaluations, not death transitions.
The profile also declares blood collapse, downed decline/stabilization, and species
vitality behavior. Downed timing and stabilization are absent from this model, and
no listed result connects the entire creature survival rule to life transitions.
This review retains the declared group rule; it does not substitute a vital-tag
shortcut or approve the whole survival claim from the predicate subset.

### BTL-04 — rejected: compatibility filter is not a complete wound transition proof

`mem_candidates_iff` is an exact, universal characterization of the candidate
filter's prosthetic, tissue, channel, depth, and part-tag constraints.
`made_part_takes_no_wound` concerns that same filter; `fracture_not_on_vine` is a
finite filter control. `setCondition_noop` and `destroy_twice_is_once` establish
structural idempotence under their explicit premises. None is a theorem that
every wound-creation route, including the named scripted `effWound` route, meets
the whole compatibility/eligible-part contract. The blow path reports unsupported
when several candidates remain, and the model has no weighted WoundVariant choice.
The positive fracture fixture also fails current pack admission. The local filter
and condition facts remain sound; the whole public wound claim remains unproved.

### BTL-05 — rejected: penalty frame does not frame all injury effects

`woundPenalty_zero_off_declared` assumes every relevant wound has a nonempty
impairment list excluding the queried capacity. It proves a zero wound penalty,
not preservation of `localCapacity`, whole-body capacities, dependencies, gear,
or sensory state across an injury transition. An empty impairment list means all
capacities in the definition, so it cannot be silently excluded from the claim.
`eye_loss_witness` checks one body's summary and equality of its zero grip
capacity; it does not assert preservation of casting. Structural condition changes,
ancestor effects, prosthetics, and the profile's scoped impairment statuses need
their own frame/composition result. No such whole-claim result is listed.

### BTL-06 — rejected: missing detachment invariant and temporal once-only scope

`woundBleed_zero_when_parts_gone` assumes all wound-bearing parts are Gone. It
does not establish that detachment implies Gone for admitted state, or cover all
physiology. `openStump_topmost` rules out a Gone immediate parent when a stump is
open. `dropGear_skips_lost` assumes all gear is already lost and proves that one
drop invocation emits nothing. `detached_wound_does_not_bleed` is a finite Gone
neck control. The admitted-state counterexample below has detached tissue that
still bleeds. No listed theorem establishes the stump/equipment once-only behavior
over the fight, including permitted recovery. The whole physiological and temporal
conjunction is rejected.

### BTL-07 — rejected: preferred targeting and full eligibility are absent

The four theorems establish selected-part eligibility according to the model,
no fallback from an ineligible explicit part, Gone-part exclusion, and eligibility
of weighted candidates. `partReason` checks part presence, Gone, and a restricted
tag, not height or occlusion. `locate` has no preferred aim-weight multiplier and
rejects multiple weighted candidates as unsupported. A selected explicit part in
`begin` is accepted from its caller rather than proved eligible by the selection
theorem. The public claim distinguishes preferred targeting and requires full
profile eligibility; those obligations are not established by the four lemmas.

### BTL-08 — rejected: interceptor selection is not intended/actual contact evidence

`interceptor_is_a_ward_keeper` proves side, distinctness, a live ward, and Active
life for a selected interceptor. Its conclusion does not even state the equal-band
condition present in the definition. The strike path changes the target before
locating, but there is no modeled ImpactRecord proving that intended and actual
target/part remain distinct. The profile's degree/contact surface, graze, guard,
barrier, and on-contact/on-hit effects are absent. The theorem proves a selector
property, not the whole actual-contact contract.

### BTL-09 — rejected: reach-only theorem; selector counterexample

`expand_stays_within_reach` excludes own-target abilities and proves only distance
for a member of one expansion. It says nothing about every affected target's
selector, anatomical restriction, or validity at effect delivery. The checked lane
counterexample below includes a same-side secondary actor for an enemy-target
ability while `targetable` rejects that actor. This finding is about the Lean
model and stated selector contract; it is not a claim about production targeting.
Movement, unsupported shape classes, and effect-by-effect revalidation also remain
outside the listed theorem's conclusion.

### BTL-10 — rejected: stale-generation checks do not prove instance/sharing identity

`ready_with_a_stale_generation_is_ignored` and
`resolve_with_a_stale_generation_is_ignored` correctly ignore stale clock
occurrences under successful clock lookups. `nonzero_generation_is_stale` refuses
a nonzero submitted source generation after explicit pending/actor/known/visual
premises. Those premises are inhabited by the source-loss controls, rather than a
theorem that rejects every action. None of the three proves `grantKnown` instance
identity, `boundClock` binding, independent grants, intended clock sharing, or
resource sharing. Resources are absent in the reduced fight model. The full claim
is not implied by checking its rebinding token.

### BTL-11 — rejected: future-start clause has a current model counterexample

The local release-preservation, unreleased-startup cancellation, cancellation frame,
lost-anchor readiness, and no-pending submission lemmas are real universal results
with explicit clock/action/state premises. The lost-anchor cancellation/refusal
and intact-anchor controls are concrete states; their positive branch starts an
action, so this is not an all-refusal model. However,
`queued_turn_then_source_loss_starts_action` is itself a listed theorem: readiness
creates pending input, crippling the anchor preserves that input, and submission
starts startup. Thus the public future-start prohibition is not established by
the readiness guard. The weakened-readiness witness demonstrates why that guard
matters but does not remove the pending-turn counterexample. No native interleaving
conclusion follows from it.

### BTL-12 — rejected: finite startup control and empty projectile do not prove lifecycle

`cancelInvalidWork_keeps_projectiles` universally frames a particular projectile
slot across invalid-work folds. `fall_cancels_due_released_startup` checks two
concrete clocks after a specific fall. `fall_preserves_and_resolves_launched_projectile`
checks retained work and a resolution whose ability has no effects: it emits
Resolved and retires work, without damaging a target. The public lifecycle covers
all removal/startup states, frozen offense, actual projectile impact, and authored
sustained source dependencies. `workValid` lacks several stated dependencies,
including the full control/grip/source-capability and owned-status behavior. A
work-retention frame and these finite examples do not certify that lifecycle.

### BTL-13 — rejected: successful draw theorem does not cover all equipment use

`draw_requires_hands` derives an equipment/grip lookup, weapon kind, and enough
entries in `drawHands` from a successful draw. It does not conclude valid placement,
usable post-draw gear, held/stowed state, or available ability source.
`two_handed_draw_needs_two_hands` and `crippled_mount_drops_the_weapon` are concrete
controls, not universal use/rearm statements. `recoverable` does not represent the
profile's dropped-band restriction. `drawApply` can choose an authored belt part
without checking that the belt remains usable, as the public gaps already state.
The full mount/grip/state/source conjunction has no listed composition theorem.

### BTL-14 — rejected: finite battle-to-battle witness omits world and full state

`carryover_ids_below_next` assumes all source identities are below the counter;
it preserves that bound in emitted injury entries. `allocateInjury_fresh` gives
the current counter and increments it; uniqueness requires the prior invariant.
`withInjury_keeps_identity` preserves an existing part identity.
`carryover_roundtrip_witness` proves conditions, counter, injury IDs, detached flags,
vitality, and wounds for the single maimed fixture. It does not quantify over
fighters, establish the premise invariant inductively, or include the world
write-back/reentry transition. The profile's broader carried body/treatment state
also contains fields absent from the modeled Carryover. No whole battle-world-battle
statement follows from this finite identity-preserving example.

### BTL-15 — rejected: identity key differs from the public extraction identity

`extract_at_most_once` proves that extracting the same CarriedInjury from the
returned ledger fails on a second call. `crippled_is_not_extracted` rules out a
non-Gone condition. The allocation and with-injury results concern injury counters
and stable structural IDs. The ledger stores `i.id`, while the public profile
requires once per `i.part` per BossReset epoch and also allows wound entries on a
detached part. The checked two-injury/same-part example below extracts twice in
one ledger. No party-win, actual boss, claimant/share, drop-table, reward, or reset
transition appears in this abstraction. The whole extraction/loot/reward claim is
rejected without altering the epoch rule or narrowing it to injury IDs.

### BTL-16 — rejected: no universal composition; side-ID/profile mismatch

`moveTide_bounded` assumes a nonnegative bound and bounded initial tide.
`third_side_fall_moves_no_tide` concerns side *index* at least two, not actual side
ID at least two. `fDie_dead_is_noop` establishes the dead-actor branch.
`tide_rule_witnesses` evaluates five numeric shifts. The five composed defeat,
zero-start, ordinary-death, phase-only, and two-fall controls are finite states.
They establish useful nonvacuous examples but no universal ordering theorem over
valid states/occurrences/next affected decisions. In addition, the relabeled-side
probe below shows side ID 2 changes tide when it is the second present side;
the profile states that only IDs 0 and 1 do so. Bounds permit these IDs; no public
assumption says both 0 and 1 must be present. Deed effects, observers, and threshold
phase scheduling are not supplied by these results.

### BTL-17 — rejected: assist counterexample and absent attribution channels

`friendly_fall_credits_no_kill` correctly frames the same-side killer case.
`same_side_helper_currently_receives_assist` and the killer-side control are finite
checks that every non-killer attacker history entry receives an assist once an
opposing killer exists. In particular, a helper on the fallen fighter's side
receives an assist. These are not proofs of side-specific attribution; the first
is a counterexample to that public expectation. `woundBy`/`partBy` remember actor
indices without the full origin key, and the model lacks world rewards, morale,
and full observation/phase-learning channels. The public conjunction remains
unproved regardless of the kill-only frame.

### BTL-18 — rejected: fixed fuel is not convergence and invariant restoration

`settleOne_settled` says that one fighter still present after its local step has
`survivalLost = false`. It neither proves a decreasing ranking nor the body's
source/equipment post-invariants. `occ_tie_is_insertion_order` assumes matching
tick/phase/source and proves the seq comparison; it is not full occurrence-order
or settlement correctness. `held_field_fixture_sets_over_flag` proves only one
concrete over flag, and `two_standing_sides_keep_conclusion_open` is a concrete
nonterminal control. `settle`/`fSettle` execute `fighters.length + 1` folds without
a completion predicate. Trigger/reaction cascades, all fixed-point conditions,
queue/work closure, and bounded stall/error behavior are not proved by that
definition. The terminal witness also lies outside the anatomy assumption that
fewer than two standing sides is unsupported.

### BTL-19 — rejected: permitted-input equality is not a complete knowledge contract

The five BattlePolicy theorems prove noninterference under `Equivalent`, blind
part-rejection equality, species/threat retention upon detection, and the two
adjacent-hearing controls. `Equivalent` already equates species/threat and detector
output; the disclosure policy for those fields is not proved by this equality.
The two Choices equality/count theorems assume identical permitted `Request`
records. The own-health and hidden-health-leak fixtures distinguish the allowed
input from a deliberately weakened builder; they do not prove the real builder's
policy correctness. The model can represent any Request values, has no remembered
position/history consistency invariant, and has no native serialization bridge.
The public assumptions acknowledge these boundaries; they do not establish the
whole sensory/observation/choice/no-fabrication claim.

## Reproducible model counterexamples

These are the exact additional expressions proved in the scratch probe. They can
be reproduced by importing `Aincrad.Battle.FightTheorems` and
`Aincrad.Battle.Weakened`, opening `Aincrad.Battle`, and checking the following
ordinary kernel-decided examples against the frozen model. They are intentionally
not production traces or proposed gameplay changes.

```lean
-- One physical part, two injury IDs, two successful extractions.
example :
    let i := severedInjury
    let j := { i with id := 5 }
    extract { consumed := [] } i = some { consumed := [4] } ∧
    extract { consumed := [4] } j = some { consumed := [5, 4] } := by
  decide

-- Current admission does not establish detached => Gone.
def reviewBleedPack : Pack :=
  { referencePack with bloodMax := some 100, wounds := [bleedingWound] }
def reviewDetachedInjury : InjuryInit :=
  { bled := 0, care := 0, condition := .sound, damage := 0,
    detached := true, id := 0, part := 0, permanent := false,
    prosthetic := none, severity := 1, treated := false, wound := some 0 }
def reviewDetachedActor : ActorInit :=
  { referenceActor 0 0 [] with injuries := [reviewDetachedInjury] }
example :
    admit reviewBleedPack [reviewDetachedActor, referenceActor 1 1 []] = none := by
  decide
example :
    let f := enterFighter reviewBleedPack reviewDetachedActor
    (f.part 0).detached = true ∧ woundBleed reviewBleedPack f = 5 := by
  decide

-- Per-target enemy eligibility does not follow from lane expansion.
def reviewLaneAbility : AbilityDef :=
  { sourceLossAbility with target := .enemy, shape := .lane }
example :
    2 ∈ sameKillerSideAssistControl.expand sourceLossPack 0
      reviewLaneAbility (some 1) ∧
    sameKillerSideAssistControl.targetable sourceLossPack 0
      reviewLaneAbility 2 = false := by
  decide

-- The model uses the present-side index, not the actual side ID.
def reviewRelabeledSides : FS :=
  { decisiveFallWitness with fs := decisiveFallWitness.fs.map fun f =>
      if f.side = 1 then { f with side := 2 } else f }
example :
    reviewRelabeledSides.sideOf 1 = 2 ∧
    (reviewRelabeledSides.fDie decisiveFallPack 1).tide = 75 := by
  decide
```

The direct-state lane and relabeled-side examples do not claim a proved pump path
from `FS.enter`. No registered state-validity/reachability predicate excludes those
states or proves the necessary restriction. Conversely, the detached-bleed example
explicitly passes the current modeled `admit` with two actors on two sides. It is
therefore a concrete gap in the model's admitted-domain invariant, not merely an
arbitrary malformed Fighter. Native admission may impose further constraints; that
is outside this independent formal review.

## Certification decision

Candidate IDs BTL-01, BTL-02, BTL-03, BTL-04, BTL-05, BTL-06, BTL-07, BTL-08,
BTL-09, BTL-10, BTL-11, BTL-12, BTL-13, BTL-14, BTL-15, BTL-16, BTL-17, BTL-18,
and BTL-19 are all rejected for whole-claim approval for the reasons above. Local
universal lemmas, checked concrete instances, independent statement acceptance,
native conformance, and subject qualification remain separate evidence classes.
Passing proof-integrity checks do not close these semantic obligations. No source
or premise was changed to obtain an approval, and no Native or R8 promotion is
authorized by this review.

## Current rejected-subject binding

The reviewer identity for this complete review and its nineteen decision records is
`formal-battle-current`. `BTL-01.json` through `BTL-19.json` record `decision: rejected`
under `a2-verification-review/1`; each subject object is copied in full from the
current stable exported review subject. These records make the completed rejection
explicit. They do not approve any local lemma as a substitute for its whole public
claim and do not authorize a Native or R8 status promotion.

Before this binding, the current register repair was checked against the reviewed
register: every BTL-01 through BTL-19 evidence list appends exactly `checker-run`
and `recovery-drill` to the previous five classes. Both added classes already had
`not-applicable` status keys. Every status is unchanged, and no existing evidence
obligation is removed. All nineteen statements, formal declaration lists, definition
dependencies, assumptions, witnesses, negatives, gaps, and profile IDs compare
equal to the reviewed fields. The battle profile and reviewed battle/information/
arithmetic model source files are unchanged by that repair. Thus the mathematical
review and all rejection reasons remain current, while the repaired required-class
lists require the newly exported claim bindings rather than reused claim hashes.

Certificate validation compares each entire object to the prescribed schema,
contract ID, reviewer identity, rejected decision, and exact exported subject,
including the statement, claim, profile, and every formal registry fingerprint.
All nineteen whole-object equality checks pass. The parent owns wiring the actual
reviewer declaration into the register. The separately reported complete proof gate
does not change any rejection above. Existing canonical `BTL-*.md` reviews were
left untouched; all nineteen canonical paths already exist in the root tree.
