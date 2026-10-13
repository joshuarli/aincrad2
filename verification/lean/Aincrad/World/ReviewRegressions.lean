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

def clockedTransfer : World :=
  { (witnessSpec.build.transfer (.wallet 0) (.wallet 1) 1).getD witnessSpec.build with time := 1 }

theorem clock_mutation_preserves_validity : ValidB clockedTransfer := by decide

theorem clock_mutation_breaks_transfer_frame : ¬ TransferFrame witnessSpec.build clockedTransfer := by
  intro frame
  have h := frame.time
  change (1 : Nat) = 0 at h
  omega

end Aincrad.World
