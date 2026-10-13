# Fresh tranche review, 2026-10-13

Reviewed snapshot `1f71273b`, integrating the battle `0e646de6`, world-frame `e13f630e` and settlement `2a323543` lane work (integrated world and settlement commits `fd1de0b6` and `1f71273b`). This is an independent formal review of the exact 12 battle-hardening, 5 world-frame and 9 settlement rows. The first phase read plain-language contract statements and assumptions, Lean source and elaborated declarations, then constructed independent Lean controls. No Rust, corpus, previous review, generator or derivation note was inspected. No applicable listed skill added a workflow requirement to this bounded formal review.

The 26 named rows below are individually approved at their exact fingerprints for their actual statements. Twelve existing battle fingerprints are also individually approved after comparing their definition closures. None of these approvals closes the full public BTL-01, BTL-11, WLD-03, WLD-10, WLD-11 or WLD-12 obligation. There are no model or registry edits in this review.

## Public obligation versus hypotheses

| Obligation | What the declarations establish | Boundary found independently |
|---|---|---|
| BTL-01: accepted anatomy has valid references, permitted attachments and well-formed survival/capability rules | A clear modeled body fault implies tag/tissue/survival-tag, capacity and slot references are valid, and capacity contributions are nonnegative. Admission implies that clear gate. | Admission still accepts a referenced equipment definition with slot 99 and integrity -1. An older forest-only check accepts a dangling body tag. Attachment classes, full equipment-definition validity, survival/capability invariants, aggregate capacity bounds and runtime arithmetic/name constraints are not proved. |
| BTL-11: lost required source/capability invalidates unreleased action and future starts | The per-clock startup lemma needs an existing fighter, clock and unreleased action, plus the explicit unusable-gear or crippled-anchor predicate. The no-pending refusal needs `over = false` and `pending = none`. | `ready` on a lost anchor returns the state unchanged; it does not clear an existing pending turn. A modeled sequence `ready → fSetCondition → submit` starts an action after anchor loss. Whether that sequence is reachable through the production pump/controller boundary is unproved here. A malformed missing-gear reference does not satisfy the lemma's lost-source predicate and does not cancel in `lostStep`. |
| WLD-12: unrelated state and named invariants across finite traces | Success implies a field footprint for every one of the 13 modeled effect constructors. Trace lemmas compose the static union; refused prefixes preserve fields outside the attempted effects' union. | The footprint treats entire function-valued collections as fields. A valid wallet/purse corruption changes wallet 2 while satisfying the wallet-to-purse transfer footprint. It is not shown to be an actual `apply` result. Per-index equations and inventoried production primitives outside the model remain open. |
| WLD-10/11: battle/world relations and once-only settlement at causal identity | Conditional on a supplied terminal payload and retained frame, `complete` uses identity, terminality and the frame's settled flag, then applies the seven stated scalar/list effects. Recompletion with any payload is identity. | A terminal frame with `held = false`, generation 99, or a preexisting receipt still completes. Resetting the settled flag repeats minting. Bodies, ownership relations, payload eligibility, loot uniqueness, callback effects, frame retention and controller-generation ingress are not modeled or proved. |

The pending-turn counterexample is a formal boundary finding, not a claimed production defect. It blocks reading the no-pending witness as an unconditional theorem about future starts. Production reachability needs its own minimal reproduction before any fix is inferred.

## Individual statement decisions

All names in this table are qualified by `Aincrad.Battle`, `Aincrad.World` or `Aincrad.World.Settlement` as given in the exact entries below.

| Declaration | Approved meaning and material hypotheses |
|---|---|
| `Pack.bodyPartFault_none_implies_references_valid` | Clear per-part gate implies the four modeled validity predicates; it does not assert complete pack validity. |
| `Pack.bodyFault_none_implies_references_valid` | Clear whole-body gate implies the combined body-reference predicate, including optional stump treatment. |
| `admit_requires_body_fault_clear` | An accepted actor list implies the modeled body gate was clear; acceptance is `none`. |
| `body_table_references_are_checked` | A satisfiable admitted reference case, bad mount, and tag/capacity/slot refusal controls; a finite witness. |
| `released_action_survives_source_loss` | Existing released action makes one `lostStep` identity; it does not guarantee all authored work survives death or source loss. |
| `unreleased_startup_source_loss_cancels` | Existing fighter/clock/startup action plus explicit lost-source predicate selects `cancelAction`. |
| `cancel_action_resets_clock_and_frames_work` | Existing action resets generation and recovery, appends one interruption/readiness occurrence and preserves the listed fields, explicitly including pending and work. |
| `ready_with_lost_anchor_is_ignored` | Matching clock/fighter/generation and crippled-or-worse anchor imply state identity, not an unconditional no-pending conclusion. |
| `submit_without_pending_refuses` | Non-ended battle and absent pending turn imply `not-your-turn`. |
| `lost_anchor_cancels_and_blocks_future_start` | Concrete living fighter, startup action and no initial pending turn: loss cancels and readiness does not offer another turn. |
| `lost_anchor_submit_is_refused` | The same concrete no-pending path refuses the controller input. |
| `intact_anchor_allows_future_start` | Nonvacuous sound-anchor control offers a turn and starts the authored startup action. |
| `apply_footprint` | Every successful modeled constructor preserves each top-level field absent from its static write set; no validity hypothesis required. |
| `run_footprint` | A successful finite trace preserves fields absent from the static union. |
| `runPrefix_footprint` | Any committed prefix, including refusal, preserves fields absent from the attempted trace union. |
| `unrelated_balance_mutation_passes_transfer_frame` | Valid aggregate money state and legacy transfer frame can admit balanced unrelated corruption; explicitly negative evidence. |
| `transfer_wallet_omission_breaks_frame` | A real successful transfer changes wallet, disproving a weakened write set omitting that field. |
| `settled_identity` | Any retained settled frame is unchanged regardless of requested identity or payload. |
| `complete_twice` | Recompletion at the same supplied identity is unchanged even if the second payload differs; no initial eligibility hypothesis needed. |
| `unrelated_identity` | Unequal episode/index identity makes completion identity. |
| `nonterminal_identity` | Nonterminal frame makes completion identity. |
| `completion_effect` | Matching retained identity, terminal and unsettled frame establish settled, unheld, incremented index/time/sources and appended loot/receipt. |
| `witness_applies` | Eligible positive control applies a nonzero time/mint/loot payload. |
| `changed_index_refused` | Same episode with a different encounter index is refused. |
| `missing_guard_duplicates_effect` | Removing the gate duplicates the nonzero payload effect; a negative control. |
| `reset_settled_duplicates_effect` | Externally clearing the retained settled flag permits duplicate effects; retention is a real assumption. |

Exact approved new entries:

```text
Aincrad.Battle.Engine Aincrad.Battle.Pack.bodyPartFault_none_implies_references_valid ad8a4cacf7f66479c73d56cb3e2782f568545ecbb473bf8f90f76612b0053484
Aincrad.Battle.Engine Aincrad.Battle.Pack.bodyFault_none_implies_references_valid 2d0f7e7705ba6ebf407fa4f8f5adf38f91485285941a66dde14f2c130b619340
Aincrad.Battle.Theorems Aincrad.Battle.admit_requires_body_fault_clear 37eff5d1ff1ea0ae2542367393a465f810125fe6e7827133bb56213b12d20200
Aincrad.Battle.Theorems Aincrad.Battle.body_table_references_are_checked 9a48c5c514ec8eb70c49562868f0b6858fa255c6ac8f96a017d216c8d506c4e5
Aincrad.Battle.FightTheorems Aincrad.Battle.released_action_survives_source_loss ed25f568890cb4bc24edaf4bee413f29ba7792bb3783d238b002e3a80c467b3e
Aincrad.Battle.FightTheorems Aincrad.Battle.unreleased_startup_source_loss_cancels 9c7746fa969323b26c3760c11af6587022f534df1814193e3a2604ca60c68f27
Aincrad.Battle.FightTheorems Aincrad.Battle.cancel_action_resets_clock_and_frames_work e24f71abdfa8bf35c940f8c8be315209f53269f7b1613b4ff416fcb00f096555
Aincrad.Battle.FightTheorems Aincrad.Battle.ready_with_lost_anchor_is_ignored aa393ff6b419fb3b65c56d8a68f7de46f7265245eb23d532aa9dc2454d48db65
Aincrad.Battle.FightTheorems Aincrad.Battle.submit_without_pending_refuses 94461e0a06c10527cbe93d28fdb5134f7eb1385f3b601968afda20be36038295
Aincrad.Battle.FightTheorems Aincrad.Battle.lost_anchor_cancels_and_blocks_future_start a3a03af07df310bd9fcb3371dd98cf646a4ea5e3395b6339f17d7f0628d1eddc
Aincrad.Battle.FightTheorems Aincrad.Battle.lost_anchor_submit_is_refused b4cc5e303d3409b4764db4389d0fc99fd3a750d5b3d700b3435b4ad1b6998b2b
Aincrad.Battle.FightTheorems Aincrad.Battle.intact_anchor_allows_future_start 6c13d0b641057ce06c6a35dc759b3ff52066f1be30aba6e9b7f2b24bfa3c816a
Aincrad.World.Footprints Aincrad.World.apply_footprint 22d0db890c85e54a29c7fb9afafeb981f0dc5ef214f65bda0ab916adaa5eed4a
Aincrad.World.Trace Aincrad.World.run_footprint 93b664923ea95777c82ac020bc9ebe715f36d25dbac0d3d1b47bcb7428af9156
Aincrad.World.Trace Aincrad.World.runPrefix_footprint bb4d6d08a7eb7d7f78037fc34ef40342ec23ed4f3007bf0e290b9b01541123a5
Aincrad.World.ReviewRegressions Aincrad.World.unrelated_balance_mutation_passes_transfer_frame c335ce9b67d1dc8d236c6c2f04ea957f9b595586f1edaa5ccbdb9ae9d6fc1598
Aincrad.World.ReviewRegressions Aincrad.World.transfer_wallet_omission_breaks_frame 0e7973bdd0223465d57558dacb79cfe2485aed73378388ce57ba5850d045d5b8
Aincrad.World.Settlement Aincrad.World.Settlement.settled_identity e722c5e088e51b5b7032917746658b0e2c7e9c9b78564660947ac0eda70950d4
Aincrad.World.Settlement Aincrad.World.Settlement.complete_twice c5fa55b52e5a552b31b2b35772b1966f3dd1c0bb7581ed9c6b56dc8354257918
Aincrad.World.Settlement Aincrad.World.Settlement.unrelated_identity 60967c117d78e7dd194338966b07c2870048204823eb4de555968144774c904e
Aincrad.World.Settlement Aincrad.World.Settlement.nonterminal_identity 1ef8393ca97fe9bc139fb58fab3aacb8d702a60041e6bc94e6274417b0eb8c94
Aincrad.World.Settlement Aincrad.World.Settlement.completion_effect f74a012fbc1bfedcd08ac8d429eb3b6bc843d254401556429ff7efe380a4d3d5
Aincrad.World.Settlement Aincrad.World.Settlement.witness_applies 07db838d670151597d5680c8271c7dd9082f0942739ff2483b958a90a098e9fa
Aincrad.World.Settlement Aincrad.World.Settlement.changed_index_refused 92a200057432759c1ed53a89fb4c6d8182c12d4428f7773dcadabfc1164282b9
Aincrad.World.Settlement Aincrad.World.Settlement.missing_guard_duplicates_effect f7e7b05057fe3a2587bfca160defa6ac1697cfe76d4b123972e9901c2bf40b2c
Aincrad.World.Settlement Aincrad.World.Settlement.reset_settled_duplicates_effect 7d9a83977ae486d513a2bef291dce1a54cd78f9bef7105463286a6913a23472b
```

## Existing Battle Admit/Engine/Fight closures

The admission refusal payload changes from `BodyDef.Fault` to `PackBodyFault`; `admit` now calls the body-local pack gate. The new `Pack.partCapacityRefsValid` introduces a generated pair matcher. No existing source definition of `partHasGrip`, `setCondition`, `drawEquipment`, `settleOne` or `FS.resolveAction` changes in this tranche.

The audit of the 53 existing `Theorems`/`FightTheorems` entries rejects exactly the following 12 recorded fingerprints. To explain each rejection, I traversed each elaborated type's definition closure using the audit's expression serialization, excluding theorem proofs and stopping at toolchain constants. I compared the pinned baseline artifacts at `8f6c45ea` with freshly built candidate artifacts. Replacing only the generated name `Aincrad.Battle.partHasGrip.match_1` with `Aincrad.Battle.Pack.partCapacityRefsValid.match_1` in the baseline closure makes every one of the 12 serialized-closure hashes equal its candidate fingerprint. This checks the matcher type/value as well as all other closure entries; it is not a blanket assumption that hashes changed harmlessly.

I therefore approve exactly these replacements individually, preserving each statement's previous bounded meaning. In particular, `setCondition_gone_subtree` and `destroy_twice_is_once` retain length/index/live-part hypotheses; `draw_requires_hands` still starts from a successful draw; `settleOne_settled` still conditions on the resulting fighter being present; and stale-generation resolve still requires an existing clock and unequal generation. The concrete neck, eye, bleed, handedness, mount and carryover statements remain finite controls.

```text
Aincrad.Battle.Theorems Aincrad.Battle.setCondition_gone_subtree 9d04c87ceee0abdca7f87aac2984fc260234ccdeb1f5d959d5b475f770bb4f2a
Aincrad.Battle.Theorems Aincrad.Battle.neck_loss_takes_the_head ff537266e0c4dc87baf5be5dad4381a5f317e55288c2a04673bbbe071498244f
Aincrad.Battle.Theorems Aincrad.Battle.setCondition_noop 799ac8480559937e6b55e39454d0c2dcb0080245dda5ff78bb075173058ec93e
Aincrad.Battle.Theorems Aincrad.Battle.destroy_twice_is_once 1c58b85c5c26915f7bc85a344d94c1a0565dad52fced3e2dbd56555ff704bfb3
Aincrad.Battle.Theorems Aincrad.Battle.eye_loss_witness 3764156df20edeb058c6059a7fcf5e97c24e48b7f73e56334cb0236c68cca957
Aincrad.Battle.Theorems Aincrad.Battle.detached_wound_does_not_bleed 588cc455b85c8083d2ad1fba8186db44b019520bd46907e9a5da1326568e9c6e
Aincrad.Battle.Theorems Aincrad.Battle.draw_requires_hands 06c0f9cfe67a78a1a7c245ba9ee61cdaba74d4d2923913f28e2724ae99056111
Aincrad.Battle.Theorems Aincrad.Battle.two_handed_draw_needs_two_hands cddce064cb43d04ebb1c644c53d006e12048a598779d0706a49b9e07e109f01a
Aincrad.Battle.Theorems Aincrad.Battle.crippled_mount_drops_the_weapon 924bd3bba9b01f71fcee6d724ee3b5c6402873522dca7fe9d0bcc61cb034e394
Aincrad.Battle.Theorems Aincrad.Battle.carryover_roundtrip_witness e5a917aea75b0d95b83f037d38fa87f838f00f9e95ae5dd6b2cae80c9583b0d5
Aincrad.Battle.Theorems Aincrad.Battle.settleOne_settled 6711c1c6b0904eb4e48dbcd1c5fde7b36bb2d49a9dab1b7071de9d07d97bc5c1
Aincrad.Battle.FightTheorems Aincrad.Battle.resolve_with_a_stale_generation_is_ignored 68573d78c6ef24b0cb07b6868a84850e1ee8aba3e63017d7a8b3ac011c0f6509
```

The other 41 existing entries matched their recorded fingerprints. No approval is issued for an unlisted fingerprint or for changed public obligations.

## Independent controls

The following complete Lean source compiled with the scoped candidate imports. It contains hostile/weak controls and nonvacuous positives. It can be saved below repository-root `.work/tmp` and checked with `lake env lean` from `verification/lean`; it is deliberately outside the accepted `Aincrad.+` globs.

```lean
import Aincrad.Battle.Theorems
import Aincrad.Battle.FightTheorems
import Aincrad.World.ReviewRegressions
import Aincrad.World.Settlement

namespace TrancheFresh
open Aincrad.Battle

def badEquipment : Pack :=
  { referencePack with equipment := [{ kind := .weapon 1, natural := false, slot := 99, integrity := -1 }] }

example : admit badEquipment referenceActors = none ∧
    (badEquipment.equipment[0]?).map (·.slot) = some 99 := by decide

def lostPending : FS :=
  { FS.fSetCondition sourceLossPack sourceLossReadyState 0 none 0 .crippled
    with pending := some (0, 0) }

example : (FS.ready sourceLossPack lostPending 0 0 0).pending = some (0, 0) ∧
    match lostPending.submit sourceLossPack sourceLossSubmit with
    | .error _ => False
    | .ok begun => ((begun.fx? 0).bind (·.clock? 0)).any
        (fun k => k.phase = .startup) = true := by
  refine ⟨by decide, ?_⟩
  rfl

def pendingThenLoss : FS :=
  FS.fSetCondition sourceLossPack
    (FS.ready sourceLossPack sourceLossReadyState 0 0 0) 0 none 0 .crippled

example : pendingThenLoss.pending = some (0, 0) ∧
    match pendingThenLoss.submit sourceLossPack sourceLossSubmit with
    | .error _ => False
    | .ok begun => ((begun.fx? 0).bind (·.clock? 0)).any
        (fun k => k.phase = .startup) = true := by
  refine ⟨by decide, ?_⟩
  rfl

def missingGearStartup : FS :=
  sourceLossState .startup (some { sourceLossAction with via := some 0 })

example : (missingGearStartup.fs[0]?).map (·.gear) = some [] ∧
    FS.lostStep sourceLossPack 0 missingGearStartup 0 = missingGearStartup := by decide

example : admit referencePack referenceActors = none := by decide
example : (FS.ready sourceLossPack sourceLossReadyState 0 0 0).pending = some (0, 0) := by decide
example : danglingTagPack.body.wellFormed = true ∧
    danglingTagPack.bodyFault = some .invalidTagReference := by decide

def withoutCancellation : FS :=
  sourceLossStartupState.setFighter 0
    (setCondition sourceLossPack.pk
      (enterFighter referencePack (referenceActor 0 0 [])) 0 .crippled).1

example : ((withoutCancellation.fx? 0).bind (·.clock? 0)).bind (·.action) =
    some sourceLossAction := by decide

open Aincrad.World

def unrelated : Aincrad.World.World :=
  { witnessSpec.build with wallet := upd witnessSpec.build.wallet 2 19, purse := upd witnessSpec.build.purse 0 6 }

example : ValidB unrelated ∧
    EffectFootprint (.transfer (.wallet 0) (.purse 0) 1) witnessSpec.build unrelated ∧
    unrelated.wallet 2 ≠ witnessSpec.build.wallet 2 := by
  refine ⟨by decide, ?_, by decide⟩
  intro field h
  cases field <;> simp_all [Effect.writesField, Holder.field, World.sameField, unrelated]

example : (witnessSpec.build.run [.transfer (.wallet 0) (.wallet 1) 3]).map
    (fun w => (w.wallet 0, w.wallet 1, w.wallet 2, w.time)) = some (7, 3, 20, 0) := by decide

example : (witnessSpec.build.runPrefix [.transfer (.wallet 0) (.wallet 1) 3,
    .transfer (.wallet 0) (.wallet 1) 100]).wallet 0 = 7 := by decide

open Aincrad.World.Settlement

def unheld : Frame := { witness with held := false, generation := 99 }
def priorReceipt : Frame := { witness with receipts := [witness.identity] }

example : (complete unheld unheld.identity reward).sources = 20 := by decide
example : (complete priorReceipt priorReceipt.identity reward).receipts =
    [witness.identity, witness.identity] := by decide
example : complete (complete witness witness.identity reward) witness.identity
    { elapsedMillis := 1, minted := 999, loot := [3] } =
    complete witness witness.identity reward := by decide
example : complete witness ⟨8, 2⟩ reward = witness := by decide

def resetGuard (f : Frame) (p : Payload) : Frame :=
  complete { f with settled := false } f.identity p

example : (resetGuard (resetGuard witness reward) reward).sources = 40 ∧
    (complete (complete witness witness.identity reward) witness.identity reward).sources = 20 := by decide

end TrancheFresh
```

The admitted malformed equipment and missing-gear states are deliberately hostile. The latter has no established initialization/reachability proof. The unrelated-balance state is independently validated and satisfies the field footprint, but is not asserted to be the committed result of the named transfer. These distinctions prevent mistaking insufficiency of a predicate for a violated successful-operation theorem.

## Failed approaches and parking

Four attempted extensions were kept at their original claims and parked after three genuinely failed Lean proof approaches each. `.work/tmp/TrancheParked.lean` exited 1 with 12 failed examples, outside accepted globs; nothing was weakened to obtain an approval.

| Attempted extension | Three failed approaches | Obstruction |
|---|---|---|
| BTL-01: admission must reject `hostilePack` | `decide`; obtain `admit_requires_body_fault_clear` then `contradiction`; unfold/simplify admission and gear fitting | `decide` proves the rejection claim false. The body-gate fact does not constrain the equipment-definition slot/integrity. |
| BTL-11: readiness after anchor loss guarantees absent pending | `decide`; definitional equality via `rfl`; simplify `FS.ready` and the hostile state | Existing pending is retained; direct evaluation proves the stronger no-pending statement false. |
| WLD-12: footprint and aggregate validity imply wallet 2 unchanged | `decide`; `rfl`; simplify the independent corruption, `upd` and `Spec.build` | The concrete target is 19 = 20. The separate positive witness proves the intended premise predicates. |
| Settlement: completion gives globally unique receipt identity from any frame | `decide`; `rfl`; simplify completion and the prior-receipt frame | The resulting receipt list has length 2. Local settled-flag idempotence needs retention and does not constrain arbitrary prior history. |

## Narrow verification and limits

Completed:

- Built only `Aincrad.Battle.Theorems`, `Aincrad.Battle.FightTheorems`, `Aincrad.World.Trace`, `Aincrad.World.ReviewRegressions`, `Aincrad.World.Settlement` and `audit`, plus their imports (41 build jobs).
- Audited the three lane-local registries: 12, 5 and 9 rows; no axioms outside `propext`, `Classical.choice`, `Quot.sound`.
- Repeated those audits with `--closure-of Aincrad.Battle.FightTheorems`, `--closure-of Aincrad.World.ReviewRegressions` and `--closure-of Aincrad.World.Settlement`, respectively.
- Fresh kernel replay passed via `lake env leanchecker --fresh` for those same three roots. Their closures contain all implicated new declarations and the existing changed battle declarations.
- Audited the 12 exact replacement rows through a scratch registry with battle closure membership; passed.
- Compared all 12 existing candidate closures to baseline after the one verified matcher-name substitution; matched.
- Compiled the independent source above successfully; ran the parked false claims and observed all 12 intended failures.

Not run or established: Rust conformance, production reachability of hostile sequences, corpus/mutation or bounded-exhaustive coverage, payload-policy and full bridge proofs, entire production builds, full simulation CI, performance gates. No production or timing change is proposed by this docs-only review. The integrator owns registry integration and wider gates.

