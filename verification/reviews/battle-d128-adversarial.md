# D128 battle removal: independent adversarial review

Reviewed 2026-10-13: base `05c94d90`, repair `e821ab56` (consumed locally as
`27d5bcb4`), and the native D128 implementation already present in that base.
This is an independent review of the removal model and its affected declarations,
not approval of the current-main implementation, the 50 R8 rows, or reference-v1.

The `FS.removeFromFight` repair is approved for its modeled clocks/actions/pending/work
projection. The eight exact existing fingerprint replacements below are approved;
the two new declarations are approved as bounded **INSTANCE** rows only.
The initial BTL-12/profile findings and their follow-up disposition are recorded
below; the final follow-up accepts the corrected scoped profile wording and instance
references without claiming whole-contract or profile qualification.
No registry, contract, profile, production or model file was authored by this review.

## Native reference and mapping

The reference is `crates/battle/src/anatomy.rs::remove_from_fight`, called by
`die`, `down` and `depart`, read with `engine.rs` scheduling, interruption,
work dispatch, cancellation and end checks. Authority is DECISIONS D128 and
BATTLE §4.1. Native behavior was inspected in source and owner tests, not executed
against a newly pinned linked engine.

| Boundary | Observed native behavior | Model/verification consequence |
|---|---|---|
| Startup cancellation | Every startup action is canceled, including released/due-now work. `cancel_source` emits SourceLost and enters `cancel_action`. | New first fold removes the released exemption. |
| Refunds and recovery | Cancellation follows the ability's refund flag, restores paid gauges, adjusts that instance's uses/readiness and item use, and resets the clock at now + max(recovery_floor, 1). | No-cost/no-refund slice models interruption and floor recovery only. Refunds, items and ability accounting remain outside these theorems. |
| Every clock | After cancellation, removal increments every generation, clears every action/reaction delay, and sets Idle. Existing ready_at survives the second pass. | Startup clock advances twice; active/idle clocks once. An active action is cleared without a startup interruption. Model has no reaction_delay. |
| Stale occurrences | Queue entries remain; resolve/finish/cue check generations and ready also requires Active life. The cancellation's newly scheduled ready already has the previous generation. | The retained startup resolve and cancellation ready cannot reopen the removed clock. |
| Pending input | Only the removed actor's pending turn is cleared. | Identical model predicate; independent own/other actor controls pass. |
| Launched work | Removal does not retire work. Projectile dispatch ignores source validity; sustained work is retired after the occurrence when source validity fails. End detection waits for launched projectiles. | Work is separate from clocks. The new projectile anchor checks preservation, dispatch and retirement, not damage. |
| Same-tick lethal ordering | The pump releases eligible due actions together; the first lethal resolver removes the other fighter's startup action and invalidates its generation before its own resolver runs. | Release is not protection from field removal. Nonlethal part/gear loss remains the separate `lostStep` rule. |
| Other removal effects | Native removal clears observation intents, engagement/protection, requests recounting and refreshes company. | Those effects are not established by this clock projection or the two instances. |

This repair does not alter the same-side assist rule. `creditKill` and native
`die` still credit every other recorded attacker after an opposing killer's kill;
the constructed same-side helper counterexample and killer-side control remain true.
It also does not close the queued-turn-then-source-loss counterexample or infer that
its modeled interleaving is reachable through the production pump.

## Initial findings requiring the smallest correction

1. **Stale approved profile, blocking profile approval.**
   `verification/contracts/profiles/reference-v1.battle.json`,
   `BTL.simultaneous.mutual-lethal`, explicitly preserves due released actions and
   clock generations on removal and concludes both fighters die. Its authority quote
   is also stale. Replace that clause with D128's startup cancellation, all-clock
   invalidation, first lethal resolver and launched-projectile exception.
   Qualify `BTL.simultaneous.release-set` to distinguish part/gear loss while the
   actor remains on the field; split `BTL.source.invalidation` wording so removal
   cancels released startup too. Preserve nonlethal due-action interruption immunity.

2. **The old theorem name still implies the superseded broader rule.**
   `released_action_survives_source_loss` is true only about `FS.lostStep`.
   Its narrowed comment is correct, and its fingerprint is unchanged. Rename it
   to `released_action_survives_source_change_check` consistently in the theorem,
   main/hardening registries and BTL-11; no compatibility alias is needed.
   The current name must not be cited as a death/removal guarantee. The rename needs
   its own exact newly computed row rather than reusing the old digest blindly.

3. **BTL-12's new statement is not fully proved by its existing formal list.**
   Its sole formal entry is `cancelInvalidWork_keeps_projectiles`, which concerns
   source-validity retirement, not startup cancellation. Add the two new anchors
   below as INSTANCE evidence and dependencies on `FS.fDie`/`FS.removeFromFight`.
   Record the static empty-effect fixture and absent general removal theorem as
   gaps. Historical conformance/mutation passes do not establish the changed
   D128 semantic subject; retain that distinction until a current pinned run.

## Exact row approvals

All rows below are declared in `Aincrad.Battle.FightTheorems`. Independently
printed elaborated types and dependency-closure hashes were compared against the
CURRENT `05c94d90` hardening registry. Exactly eight of its 22 existing rows change;
the other 14 retain their recorded hashes. The changed existing theorem text,
hypotheses and concrete expected outcomes are unchanged. Their reducible closure
reaches `FS.fDie` and hence the repaired removal definition. These approvals do not
permit any other refresh or broaden any statement.

| Declaration | Previous fingerprint | Approved current fingerprint |
|---|---|---|
| `same_side_helper_currently_receives_assist` | `04439524e496404ddf8ebd18e3d7f35bf2b8d6888c0e0189e680e54d5e14fbc2` | `d8583c431d79ad5d965804334ce7601787b2b4ece6e123eda00b899be392e883` |
| `killer_side_helper_currently_receives_assist` | `0ee6831ca4fd1e197665ea411d84888804d8d46a62d3f9d5e4364dde66390a57` | `e292a8f3fb94142cdef482e11f852c44c2601be442fffa70038309a43adf1dad` |
| `decisive_fall_orders_milestone_tide_before_next_decision` | `a3ed8209f44d9ef71ad7dc162f35bb94f969e750324c863cace1de64549347cf` | `f47c881dfa79e6d9cada009b7aa11dae37e36c49366fe86f738935e41221e911` |
| `zero_vitality_start_is_not_decisive_defeat` | `40f794d686d36038b3c8e85905450398201cfb7194d262e895f6c30f4d353603` | `94bd9bba6d91d528f32662ae7d30e9063c92ed18b6ea98913e5b2be697053fb8` |
| `nondecisive_death_has_no_boss_milestone` | `b0422dce0bcc4f11fcee881ff58addee90404c57c3e54a2d4a7a7bdc24312257` | `dd46b144249915f59f7791af78087c2ccc5f8c5c8ef84d5105741251b5e18c98` |
| `two_decisive_falls_emit_one_milestone_each` | `f9122fd575aeb2ca2544c4ef50cf1421a09c6c85c3a3a496fec8188b6020635c` | `a30d483b7c4314c14f446fc8631f71cd894720b99dfb91b415bf78539ac19a03` |
| `held_field_fixture_sets_over_flag` | `6988fc9ee856c40ae7034174c0dd671cd7c01534761d14d97e1cf7ebc78bda04` | `3b5cba2a3accca1b1e3cc6c9b836b4ead3a332ec19c36ed52fa0cd0573b26cce` |
| `two_standing_sides_keep_conclusion_open` | `6054faa21fee3cfa61c569424f106037d7f2ca6e74b9fe4cd95721d741a16765` | `b17749662a5977797fbd1e33f5cbd2ecdb86812ee2321765603d57b8f2cea9b8` |
| `fall_cancels_due_released_startup` | `NEW` | `7ff1820166cee2a4f5a376e1d2c70b2c6adefe2ab61e35f08ececdc214b30834` |
| `fall_preserves_and_resolves_launched_projectile` | `NEW` | `ce3c489ca2bcfbcb76e2bd6c4dc09b35ff66e200e5e693a4bc245a409f665428` |

The eight existing rows retain their finite meaning:

- Assist counterexample/control: opposing killer gets the kill; either constructed
  helper receives one assist. Neither proves a side-selection policy.
- Decisive fall and its zero-start/nondecisive/two-fall controls: literal deaths,
  milestone/tide events and, where stated, the next concrete pending decision.
  They do not prove universal milestone/event order for all fights.
- Held-field fixture/control: one concrete terminal `over` flag and one concrete
  two-standing-side nonterminal result. Neither proves a termination rank or
  output body/source/equipment invariants.

`fall_cancels_due_released_startup` asserts the literal two-clock result of a
concrete `fDie`: released startup generation 0 becomes generation 2, Idle,
ready_at 3, no action; active generation 4 becomes generation 5, Idle,
ready_at 2, no action. It fails if the old released/due-now exemption is restored.

`fall_preserves_and_resolves_launched_projectile` asserts the literal retained
Work list and `resolveWork = .ok releasedProjectileImpact`. It detects removing
projectile work or applying sustained-source validity to projectile dispatch.
Its ability's effects are empty; the expected impact only retires work and emits
Resolved. It does not check nonzero damage, frozen offense, timing through the pump,
snapshot restoration, or native reachability of this hand-built state. The fixture
places a released startup and previously launched work on the same clock; no
submitted-input trace establishes that combination. Keep it as an INSTANCE, not a
general implementation-refinement or lifecycle theorem.

## Test audit and independent controls

Retain the native tests `physics_tests::completion::a_blow_due_on_the_tick_its_source_dies_is_dropped_not_landed`,
`source_loss_on_the_release_tick_before_the_batch_never_launches_or_pulses`,
`launched_projectile_survives_source_death_with_frozen_power_and_snapshot_work`,
`sustained_source_loss_stops_pulses_and_removes_only_owned_statuses`, and
`exact_same_clock_source_pays_resolves_and_refunds_only_its_reservation`.
They assert actual event/impact/order/accounting behavior, with literal presence and
absence checks, costs or stronger damage/restore controls. The new empty-effect Lean
instance does not replace their stronger native-boundary coverage. They were read,
not rerun; a future focused run should select each exact test on the pinned binary.

Nine independent kernel checks passed using the old remover definition read directly
from `05c94d90` and the same concrete state. The legacy path preserves the released
startup clock at generation 0; the repaired path produces generations 2 and 5.
Additional checks establish death, the interruption event, the cancellation's queued
Ready generation 1, ignored old Resolve generation 0 and Ready generation 1, cleared
own pending and preserved other-actor pending. These controls are deliberately local
and do not claim a mutual-lethal submitted-input or native oracle comparison.

## Verification and limits

Commands ran from this review worktree's `verification/lean`, with TMPDIR pointing
to PRIMARY `/home/josh/d/aincrad2/.work/tmp`:

```text
lake build Aincrad.Battle.FightTheorems
lake env .lake/build/bin/audit --registry ../contracts/battle-hardening.registry
lake env .lake/build/bin/audit --registry /home/josh/d/aincrad2/.work/tmp/review-battle-d128.registry --print
lake env .lake/build/bin/audit --registry /home/josh/d/aincrad2/.work/tmp/review-battle-d128.registry --closure-of Aincrad.Battle.FightTheorems
lake env leanchecker --fresh Aincrad.Battle.FightTheorems < /dev/null
lake env lean /home/josh/d/aincrad2/.work/tmp/review-battle-d128.lean
```

The unmodified registry correctly rejects exactly eight stale rows. The scratch
candidate containing only those replacements and the two INSTANCE additions passes:
24 declarations in three modules, zero axioms outside `propext`,
`Classical.choice`, `Quot.sound`. Both new declarations use only allowed axioms
(startup: propext; projectile: propext and Quot.sound). Fresh kernel replay and all
nine independent checks exit 0. Local Lake cache was copied into this worktree and
the affected target was rebuilt/validated against its sources; this is a scoped
fresh kernel replay with reused dependency artifacts, not a clean assurance build.

No whole proof gate, oracle/native conformance execution, Rust/native dependency
build, all-battle suite, PostgreSQL drill, release build, performance gate, formatter,
push, certificate or profile qualification was run. Universal removal, reaction and
refund fidelity, down/depart concrete controls, native extraction, and complete
settlement invariant/termination claims remain open. All 50 R8 rows remain unqualified.

## Follow-up review of `0c133b54`

Owner follow-up `0c133b54` was consumed as `a05d2aff` after the repair and
initial review. The D128 statements in `BTL.simultaneous.mutual-lethal`,
`BTL.simultaneous.release-set` and `BTL.source.invalidation` now distinguish
startup cancellation on actor removal from source-part/gear loss while living.
Their corrected authority and that scoped semantic wording are accepted.
The theorem is now precisely named `released_action_survives_part_or_gear_loss`;
its unchanged type is still solely the `FS.lostStep` implication.
BTL-12 now names both finite instances as formal declarations and witnesses and
expressly disclaims a universal startup-cancellation proof. Those corrections
close the profile contradiction, theorem-name ambiguity and missing-instance
references identified in the initial review.

Two requested metadata details remain absent from BTL-12: `depends` should include
`FS.fDie` and `FS.removeFromFight`, and `gaps` should explicitly state that the
launched-projectile instance has empty effects and establishes only dispatch and
retirement, not nonzero damage or frozen-payload parity. The detailed limit above
continues to bind this review. Historical conformance/mutation status is not fresh
D128 evidence; whole BTL-12 and reference-v1 qualification remain unapproved.

Rebuilding FightTheorems, independently printing all 24 scoped rows, a corrected
scratch registry axiom/closure audit, fresh FightTheorems kernel replay and the
nine existing independent controls all pass after this follow-up. The rename
changes exactly one additional fingerprint, to
`8d23f07d7094e93a1645ff80902986ed30426237cc2d4ed80ae8f44929ac6c00`.
All other 23 hashes match the first review: the eight prior changed closures and
the two INSTANCE additions remain exactly approved. No new native checks ran.

Patch-ready current registry rows follow. In both main and hardening registries,
remove the old `released_action_survives_source_loss ed25f568...` row and replace
it with the first renamed row. Replace only the eight previously named existing
rows; add only the two new INSTANCE rows. Leave every other existing row alone.
The persistent registries were intentionally not edited by this reviewer.

```text
Aincrad.Battle.FightTheorems Aincrad.Battle.released_action_survives_part_or_gear_loss 8d23f07d7094e93a1645ff80902986ed30426237cc2d4ed80ae8f44929ac6c00
Aincrad.Battle.FightTheorems Aincrad.Battle.same_side_helper_currently_receives_assist d8583c431d79ad5d965804334ce7601787b2b4ece6e123eda00b899be392e883
Aincrad.Battle.FightTheorems Aincrad.Battle.killer_side_helper_currently_receives_assist e292a8f3fb94142cdef482e11f852c44c2601be442fffa70038309a43adf1dad
Aincrad.Battle.FightTheorems Aincrad.Battle.decisive_fall_orders_milestone_tide_before_next_decision f47c881dfa79e6d9cada009b7aa11dae37e36c49366fe86f738935e41221e911
Aincrad.Battle.FightTheorems Aincrad.Battle.zero_vitality_start_is_not_decisive_defeat 94bd9bba6d91d528f32662ae7d30e9063c92ed18b6ea98913e5b2be697053fb8
Aincrad.Battle.FightTheorems Aincrad.Battle.nondecisive_death_has_no_boss_milestone dd46b144249915f59f7791af78087c2ccc5f8c5c8ef84d5105741251b5e18c98
Aincrad.Battle.FightTheorems Aincrad.Battle.two_decisive_falls_emit_one_milestone_each a30d483b7c4314c14f446fc8631f71cd894720b99dfb91b415bf78539ac19a03
Aincrad.Battle.FightTheorems Aincrad.Battle.held_field_fixture_sets_over_flag 3b5cba2a3accca1b1e3cc6c9b836b4ead3a332ec19c36ed52fa0cd0573b26cce
Aincrad.Battle.FightTheorems Aincrad.Battle.two_standing_sides_keep_conclusion_open b17749662a5977797fbd1e33f5cbd2ecdb86812ee2321765603d57b8f2cea9b8
Aincrad.Battle.FightTheorems Aincrad.Battle.fall_cancels_due_released_startup 7ff1820166cee2a4f5a376e1d2c70b2c6adefe2ab61e35f08ececdc214b30834
Aincrad.Battle.FightTheorems Aincrad.Battle.fall_preserves_and_resolves_launched_projectile ce3c489ca2bcfbcb76e2bd6c4dc09b35ff66e200e5e693a4bc245a409f665428
```

## Final contract metadata and two additional registered closures

Owner metadata commits `0b00b77f` and `88b9441b` were consumed as
`46a3e8c5` and `53814be6`. BTL-12 now names `FS.fDie` and
`FS.removeFromFight` as dependencies and explicitly limits the empty-effects
projectile instance to dispatch/retirement, excluding damage, frozen-payload and
production-reachability claims. BTL-12 and BTL-18 now mark conformance `not-run`
with retained pre-D128 history. These close the remaining contract-metadata and
stale-evidence findings. They do not promote full model-proof, conformance,
mutation, settlement or profile qualification.

The initial 22-row hardening registry review did not inventory the whole main
registry. The parent subsequently identified two additional registered
FightTheorems rows. Both were independently inspected and recomputed here:
their types, hypotheses and proof text are unchanged; their statement dependency
closures include the repaired removal transition. Approve exactly these additional
main-registry replacements:

| Declaration | Previous fingerprint | Approved current fingerprint |
|---|---|---|
| `resolve_with_a_stale_generation_is_ignored` | `68573d78c6ef24b0cb07b6868a84850e1ee8aba3e63017d7a8b3ac011c0f6509` | `14d9784b59c0470f92a8d9c748b503f4a971101ba30fe8c1da5271e6b606f222` |
| `fDie_dead_is_noop` | `45a2748d78ab115be2972372e91abc4f4f0ee69bce9bd69ac12f00b08e7d317b` | `cc36a57cb254ee0adf8c637e385974950961f5a0bf409362c490fc48b28936e7` |

The stale-resolve lemma quantifies over any model state/pack and clock with a
successful clock lookup and generation unequal to the queued generation; its exact
conclusion is `s.resolveAction fp a c gen = .ok s`. The early generation check
still proves it. Its 675-constant type closure includes the complete
`resolveAction` definition, whose delivery/wound/settlement branch reaches
`FS.fDie` and `FS.removeFromFight`, even though that branch cannot run under
the lemma's stale-generation hypothesis.

The dead-noop lemma requires successful fighter/FX lookups and `f.life = .dead`;
its exact conclusion is `s.fDie fp a = s`. The unchanged dead early-return proves
it. Its 374-constant closure still serializes the other branch of `FS.fDie`,
including removal, so that definition change legitimately moves the digest.
This is a model helper about an already-dead fighter, not full native settlement
idempotency or a proof that every death pathway is covered.

Both old rows independently reject as stale and only those two reject in the
expanded scratch scope. Updating only their scratch hashes passes the 26-declaration
axiom/closure audit. Axioms are `[propext, Quot.sound]` for stale resolve and
`[propext]` for dead noop. All 24 previously audited row fingerprints remain
identical. An additional concrete dead-noop check passes with `rfl`, alongside
the prior nine controls. The affected Lean source is unchanged since the earlier
successful fresh FightTheorems kernel replay; the metadata-only commits need no
broader build. No main/hardening registry, native build, executable, Telling proof
or unrelated theorem was edited or approved by this follow-up.
