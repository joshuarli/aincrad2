import Aincrad.World.Trace
import Aincrad.World.Witnesses

namespace Aincrad.World

theorem init_rejects_missing_start :
    ({ witnessSpec with nLocations := 0, start := 99 } : Spec).init = none := by
  decide

theorem init_rejects_start_at_bound :
    ({ witnessSpec with start := 2 } : Spec).init = none := by decide

theorem validator_rejects_missing_place :
    ({ witnessSpec.build with place := upd witnessSpec.build.place 2 2 } : World).violation =
      some "player-body" := by decide

theorem validator_rejects_missing_band_address :
    ({ witnessSpec.build with address := upd witnessSpec.build.address 0 2 } : World).violation =
      some "group-bounds" := by decide

def reviewProposal (s : Status) : World :=
  { witnessSpec.build with
    nCommitments := 2
    phase := upd witnessSpec.build.phase 1 .proposed
    obligations := upd witnessSpec.build.obligations 1 [⟨2, .other, s⟩] }

theorem proposed_settlement_observed :
    ValidB (reviewProposal .pending) ∧
    ((reviewProposal .pending).settleObligation 1 0 .met).map (fun w => w.phase 1) = some .closed
    ∧ ¬ Phase.proposed.step .closed := by
  exact ⟨by decide, by decide, by simp [Phase.step]⟩

theorem proposal_terminal_overwrite_observed :
    ValidB (reviewProposal .met) ∧
    ((reviewProposal .met).endProposal 1 .refused).map
      (fun w => (w.obligations 1).map (·.status)) = some [.void] := by
  decide

theorem join_without_agreement_observed :
    (witnessSpec.build.joinBand 2 0 0).isSome = true := by decide

theorem transfer_preserves_time (w w' : World) (a b : Holder) (n : Nat)
    (h : w.transfer a b n = some w') : w'.time = w.time := by
  exact (transfer_frame w w' a b n h).2.2.2.2.2.2.2.2.time

def balancedUnrelatedMutation : World :=
  { witnessSpec.build with
    wallet := upd witnessSpec.build.wallet 2 21
    purse := upd witnessSpec.build.purse 0 4 }

/-- Aggregate validity and the nonbalance transfer frame do not pin an unrelated wallet:
an equal-and-opposite purse change keeps the money identity while changing both holders. -/
theorem unrelated_balance_mutation_passes_transfer_frame :
    ValidB witnessSpec.build ∧ ValidB balancedUnrelatedMutation
      ∧ TransferFrame witnessSpec.build balancedUnrelatedMutation
      ∧ balancedUnrelatedMutation.wallet 2 = 21
      ∧ balancedUnrelatedMutation.purse 0 = 4 := by
  refine ⟨by decide, by decide, ?_, by simp [balancedUnrelatedMutation, upd_same],
    by simp [balancedUnrelatedMutation, upd_same]⟩
  constructor <;> rfl

def omitWalletField (effect : Effect) (field : EffectField) : Bool :=
  effect.writesField field && decide (field ≠ .wallet)

def walletTransferAfter : World :=
  (witnessSpec.build.apply (.transfer (.wallet 0) (.wallet 1) 3)).getD witnessSpec.build

/-- A concrete transfer control: omitting the wallet collection from its declared
write set would claim a frame that the committed operation violates. -/
theorem transfer_wallet_omission_breaks_frame :
    witnessSpec.build.apply (.transfer (.wallet 0) (.wallet 1) 3) = some walletTransferAfter
      ∧ omitWalletField (.transfer (.wallet 0) (.wallet 1) 3) .wallet = false
      ∧ ¬ World.sameField witnessSpec.build walletTransferAfter .wallet := by
  refine ⟨?_, by decide, ?_⟩
  · simp [walletTransferAfter, World.apply, World.transfer, World.set, World.get,
      Holder.inRange, Holder.limit, purseLimit, upd, witnessSpec, witnessRules, Spec.build]
  · intro h
    have h0 := congrFun h 0
    change walletTransferAfter.wallet 0 = witnessSpec.build.wallet 0 at h0
    have hafter : walletTransferAfter.wallet 0 = 7 := by decide
    have hbefore : witnessSpec.build.wallet 0 = 10 := by decide
    rw [hafter, hbefore] at h0
    omega

def clockedTransfer : World :=
  { (witnessSpec.build.transfer (.wallet 0) (.wallet 1) 1).getD witnessSpec.build with time := 1 }

theorem clock_mutation_preserves_validity : ValidB clockedTransfer := by decide

theorem clock_mutation_breaks_transfer_frame : ¬ TransferFrame witnessSpec.build clockedTransfer := by
  intro frame
  have h := frame.time
  change (1 : Nat) = 0 at h
  omega

end Aincrad.World
