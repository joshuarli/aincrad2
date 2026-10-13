import Aincrad.World.Contracts

namespace Aincrad.World.FreshReview

def rules : Rules :=
  ⟨3, 4, 4, 4, 1, fun _ => true, fun _ => none, 1, 60, 60⟩

def setup : Spec :=
  ⟨rules, 2, 0, 0, [⟨true, 10, some 0⟩, ⟨true, 0, none⟩],
    [⟨0, 0⟩], [⟨0, [0], 0⟩]⟩

def base : World := setup.build

theorem accepted : setup.init = some base := by
  have h : ValidB base := by decide
  unfold Spec.init
  change (if ValidB base then some base else none) = some base
  simp [h]

theorem base_valid : Valid base := init_valid setup base accepted

theorem bad_start_rejected : { setup with start := 2 }.init = none := by decide

theorem missing_locations_rejected : { setup with nLocations := 0 }.init = none := by decide

theorem missing_player_place_rejected :
    ({ base with place := upd base.place 1 2 } : World).violation = some "player-body" := by decide

theorem missing_band_address_rejected :
    ({ base with address := upd base.address 0 2 } : World).violation = some "group-bounds" := by decide

def paid : World := (base.set (.wallet 0) 7).set (.wallet 1) 3

theorem transfer_success : base.transfer (.wallet 0) (.wallet 1) 3 = some paid := by rfl

theorem transfer_preserves_whole_nonbalance_state : TransferFrame base paid :=
  (transfer_frame base paid (.wallet 0) (.wallet 1) 3 transfer_success).2.2.2.2.2.2.2.2

theorem transfer_valid_control : Valid paid :=
  transfer_valid base paid (.wallet 0) (.wallet 1) 3 base_valid transfer_success

theorem clock_weakening_preserves_validity :
    Valid ({ paid with time := paid.time + 1 } : World) := by
  apply (valid_iff _).mpr
  decide

theorem clock_weakening_breaks_frame :
    ¬ TransferFrame base ({ paid with time := paid.time + 1 } : World) := by
  intro h
  have ht := h.time
  change 1 = 0 at ht
  cases ht

def paidTwice : World := (paid.set (.wallet 0) 4).set (.wallet 1) 6

theorem ordinary_transfer_has_no_retry_identity :
    base.run [.transfer (.wallet 0) (.wallet 1) 3, .transfer (.wallet 0) (.wallet 1) 3]
      = some paidTwice := by rfl

theorem transfer_trace_nonvacuous : TransferFrame base paidTwice := by
  apply transfer_trace_frame
    [.transfer (.wallet 0) (.wallet 1) 3, .transfer (.wallet 0) (.wallet 1) 3]
    base paidTwice
  · intro e he
    simp only [List.mem_cons, List.not_mem_nil, or_false, or_self] at he
    subst e
    exact ⟨.wallet 0, .wallet 1, 3, rfl⟩
  · exact ordinary_transfer_has_no_retry_identity

def proposed : World :=
  { base with
    nCommitments := 2
    phase := upd base.phase 1 .proposed
    obligations := upd base.obligations 1 [⟨1, .other, .pending⟩] }

theorem proposal_valid_control : Valid proposed := by
  apply (valid_iff _).mpr
  decide

def closedProposal : World :=
  { proposed with
    phase := upd proposed.phase 1 .closed
    obligations := upd proposed.obligations 1 [⟨1, .other, .met⟩] }

theorem actual_settlement_skips_allowed_phase :
    proposed.settleObligation 1 0 .met = some closedProposal
      ∧ ¬ (proposed.phase 1).step (closedProposal.phase 1) := by
  constructor
  · rfl
  · simp [proposed, closedProposal, Phase.step, upd]

def metProposal : World :=
  { proposed with obligations := upd proposed.obligations 1 [⟨1, .other, .met⟩] }

theorem terminal_proposal_valid_control : Valid metProposal := by
  apply (valid_iff _).mpr
  decide

def voidProposal : World :=
  { metProposal with
    phase := upd metProposal.phase 1 .refused
    obligations := upd metProposal.obligations 1 [⟨1, .other, .void⟩] }

theorem actual_proposal_end_overwrites_terminal :
    metProposal.endProposal 1 .refused = some voidProposal
      ∧ (metProposal.obligations 1)[0]? = some ⟨1, .other, .met⟩
      ∧ (voidProposal.obligations 1)[0]? = some ⟨1, .other, .void⟩ := by
  constructor
  · rfl
  · decide

theorem join_requires_no_agreement_input : (base.joinBand 1 0 0).isSome = true := by decide

def fundedBand : World :=
  (((base.joinBand 1 0 0).getD base).mint (.purse 0) 3).getD base

theorem authority_world_valid : ValidB fundedBand := by decide

theorem authority_positive : (fundedBand.actPayFromPurse 0 1 1).isOk = true := by decide

theorem authority_negative : fundedBand.actPayFromPurse 1 0 1 = .error .invalidParams := by rfl

theorem full_band_negative :
    ({ base with rules := { rules with capacity := 1 } } : World).joinBand 1 0 0 = none := by decide

theorem terminal_settlement_control : closedProposal.settleObligation 1 0 .void = some closedProposal := by rfl

theorem failed_transfer_control : base.transfer (.wallet 0) (.wallet 1) 11 = none := by decide

theorem partial_credit_breaks_accounting :
    ¬ MoneyOk (base.set (.wallet 1) 3) := by decide

theorem prefix_act_persists_after_failure :
    (base.applyTurn ⟨0, [.givePurse 3, .givePurse 11], 0⟩).world.wallet 0 = 7
      ∧ (base.applyTurn ⟨0, [.givePurse 3, .givePurse 11], 0⟩).failures = [(1, .insufficientCol)]
      ∧ (base.applyTurn ⟨0, [.givePurse 3, .givePurse 11], 0⟩).action = some .invalidParams := by decide

theorem dead_turn_control :
    ((base.markDead 1).applyTurn ⟨1, [.equip 0], 1⟩).world = base.markDead 1 := by
  exact (dead_turn_refused _ _ (by decide)).1

theorem primitive_episode_positive : (base.beginEpisode 1 1).isSome = true := by decide

theorem duplicated_container_rejected :
    ({ base with carried := upd base.carried 1 [0] } : World).violation = some "item-ownership" := by decide

theorem item_move_positive : (base.moveItem 0 (.player 1) 0).isSome = true := by decide

theorem destroyed_item_control :
    ((base.moveItem 0 .destroyed 0).bind fun w => w.moveItem 0 (.player 1) 0) = none := by decide

theorem generic_trace_success_control :
    (base.run [.transfer (.wallet 0) (.wallet 1) 3, .createItem 0 1,
      .beginEpisode 1 1, .die 1]).isSome = true := by decide

theorem generic_trace_closure_control : Valid
    (base.runPrefix [.transfer (.wallet 0) (.wallet 1) 3, .createItem 0 1,
      .beginEpisode 1 1, .die 1]) := runPrefix_valid _ base base_valid

def threeSetup : Spec :=
  { setup with players := [⟨true, 10, some 0⟩, ⟨true, 0, none⟩, ⟨true, 5, none⟩] }

def threeBase : World := threeSetup.build

def unrelatedBalanceCorruption : World :=
  { threeBase with wallet := fun p => if p = 0 then 8 else if p = 1 then 3 else if p = 2 then 4 else threeBase.wallet p }

theorem nonbalance_frame_omits_unrelated_holder :
    TransferFrame threeBase unrelatedBalanceCorruption
      ∧ ValidB unrelatedBalanceCorruption
      ∧ unrelatedBalanceCorruption.wallet 2 ≠ threeBase.wallet 2 := by
  refine ⟨?_, ?_, ?_⟩
  · constructor <;> rfl
  · decide
  · decide

#print axioms accepted
#print axioms actual_settlement_skips_allowed_phase
#print axioms actual_proposal_end_overwrites_terminal
#print axioms transfer_preserves_whole_nonbalance_state
#print axioms generic_trace_closure_control
#print axioms base_valid
#print axioms bad_start_rejected
#print axioms missing_locations_rejected
#print axioms missing_player_place_rejected
#print axioms missing_band_address_rejected
#print axioms transfer_success
#print axioms transfer_valid_control
#print axioms clock_weakening_preserves_validity
#print axioms clock_weakening_breaks_frame
#print axioms ordinary_transfer_has_no_retry_identity
#print axioms transfer_trace_nonvacuous
#print axioms proposal_valid_control
#print axioms terminal_proposal_valid_control
#print axioms join_requires_no_agreement_input
#print axioms authority_positive
#print axioms authority_world_valid
#print axioms authority_negative
#print axioms full_band_negative
#print axioms terminal_settlement_control
#print axioms failed_transfer_control
#print axioms partial_credit_breaks_accounting
#print axioms prefix_act_persists_after_failure
#print axioms dead_turn_control
#print axioms primitive_episode_positive
#print axioms duplicated_container_rejected
#print axioms item_move_positive
#print axioms destroyed_item_control
#print axioms generic_trace_success_control
#print axioms nonbalance_frame_omits_unrelated_holder

end Aincrad.World.FreshReview
