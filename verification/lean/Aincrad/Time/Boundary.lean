import Aincrad.Time.Admission

/-!
This abstract boundary records session state that controls whether an input is still
eligible to affect a later step. It states authority generations, opportunity lifetime,
same-opportunity supersession and the selected session fields retained by a checkpoint.
It does not model world resolution, standing decisions, combat or the pending-input sort.
-/

namespace Aincrad.Time

structure ControlGeneration where
  actor : Nat
  generation : Nat
  active : Bool
  deriving DecidableEq, Repr

def ControlGeneration.authorizes (control : ControlGeneration) (actor generation : Nat) : Prop :=
  control.actor = actor ∧ control.active = true ∧ control.generation = generation

instance (control : ControlGeneration) (actor generation : Nat) :
    Decidable (control.authorizes actor generation) := by
  unfold ControlGeneration.authorizes
  infer_instance

def ControlGeneration.take (control : ControlGeneration) (generation : Nat) :
    Option ControlGeneration :=
  if control.generation < generation then
    some { control with generation := generation, active := true }
  else none

def ControlGeneration.revoke (control : ControlGeneration) (generation : Nat) :
    Option ControlGeneration :=
  if control.generation < generation then
    some { control with generation := generation, active := false }
  else none

structure Opportunity where
  id : Nat
  actor : Nat
  generation : Nat
  window : Window
  deriving DecidableEq, Repr

structure IngressRecord where
  instant : SessionInstant
  order : Nat
  after : Nat
  deriving DecidableEq, Repr

structure ActRequest where
  instant : SessionInstant
  order : Nat
  actor : Nat
  generation : Nat
  opportunity : Nat
  payload : Nat
  deriving DecidableEq, Repr

structure SessionFrame where
  admission : Admission
  position : Nat
  nextOpportunity : Nat
  pendingInputs : List IngressRecord
  inputLog : List IngressRecord
  controls : List ControlGeneration
  slots : List Opportunity
  turns : List ActRequest
  decisions : List Nat
  paused : Bool
  deriving DecidableEq, Repr

/-- An Act is accepted only for an active matching generation and an open opportunity. -/
def SessionFrame.canQueueAct (frame : SessionFrame) (request : ActRequest) : Prop :=
  request.instant.Valid ∧ request.order ≤ frame.admission.lastOrder ∧
    (∃ control ∈ frame.controls,
      control.authorizes request.actor request.generation) ∧
    (∃ slot ∈ frame.slots,
      slot.id = request.opportunity ∧ slot.actor = request.actor ∧
        slot.generation = request.generation ∧ slot.window.contains request.instant)

instance (frame : SessionFrame) (request : ActRequest) :
    Decidable (frame.canQueueAct request) := by
  unfold SessionFrame.canQueueAct
  infer_instance

def SessionFrame.applyAct (frame : SessionFrame) (request : ActRequest) : SessionFrame :=
  if frame.canQueueAct request then
    { frame with turns := frame.turns.filter (·.opportunity ≠ request.opportunity) ++ [request] }
  else frame

/-- Settlement removes the open opportunity and any intention attached to it. -/
def SessionFrame.settle (frame : SessionFrame) (opportunity : Nat) : SessionFrame :=
  { frame with
    slots := frame.slots.filter (·.id ≠ opportunity)
    turns := frame.turns.filter (·.opportunity ≠ opportunity) }

/-- Consume an already selected pending input once its causal position is reachable. The
selection order is supplied by the scheduler and is not specified by this frame model. -/
def SessionFrame.consumeSelectedInput (frame : SessionFrame) (input : IngressRecord) :
    SessionFrame :=
  if input ∈ frame.pendingInputs ∧ input.after ≤ frame.position then
    { frame with pendingInputs := frame.pendingInputs.erase input, position := frame.position + 1 }
  else frame

structure SessionCheckpoint where
  admission : Admission
  position : Nat
  nextOpportunity : Nat
  pendingInputs : List IngressRecord
  inputLog : List IngressRecord
  controls : List ControlGeneration
  slots : List Opportunity
  turns : List ActRequest
  decisions : List Nat
  paused : Bool
  deriving DecidableEq, Repr

def SessionFrame.checkpoint (frame : SessionFrame) : SessionCheckpoint :=
  { admission := frame.admission
    position := frame.position
    nextOpportunity := frame.nextOpportunity
    pendingInputs := frame.pendingInputs
    inputLog := frame.inputLog
    controls := frame.controls
    slots := frame.slots
    turns := frame.turns
    decisions := frame.decisions
    paused := frame.paused }

/-- A weakened checkpoint control that drops admitted but unapplied inputs. -/
def SessionCheckpoint.dropPendingInputs (checkpoint : SessionCheckpoint) : SessionCheckpoint :=
  { checkpoint with pendingInputs := [] }

def SessionFrame.restore (checkpoint : SessionCheckpoint) : SessionFrame :=
  { admission := checkpoint.admission
    position := checkpoint.position
    nextOpportunity := checkpoint.nextOpportunity
    pendingInputs := checkpoint.pendingInputs
    inputLog := checkpoint.inputLog
    controls := checkpoint.controls
    slots := checkpoint.slots
    turns := checkpoint.turns
    decisions := checkpoint.decisions
    paused := checkpoint.paused }

theorem take_invalidates_prior_generation (control : ControlGeneration) (generation : Nat)
    (h : control.generation < generation) :
    ¬ ((control.take generation).getD control).authorizes control.actor control.generation := by
  simp [ControlGeneration.take, h, ControlGeneration.authorizes]
  omega

theorem revoke_removes_current_authority (control : ControlGeneration) (generation : Nat)
    (h : control.generation < generation) :
    ¬ ((control.revoke generation).getD control).authorizes control.actor generation := by
  simp [ControlGeneration.revoke, h, ControlGeneration.authorizes]

theorem applyAct_stores_newest (frame : SessionFrame) (request : ActRequest)
    (h : frame.canQueueAct request) : request ∈ (frame.applyAct request).turns := by
  simp [SessionFrame.applyAct, h]

theorem applyAct_removes_superseded (frame : SessionFrame) (request old : ActRequest)
    (h : frame.canQueueAct request) (hold : old ∈ frame.turns)
    (hsame : old.opportunity = request.opportunity) (horder : old.order ≠ request.order) :
    old ∉ (frame.applyAct request).turns := by
  have hne : old ≠ request := by
    intro heq
    exact horder (congrArg ActRequest.order heq)
  simp [SessionFrame.applyAct, h, List.mem_append, List.mem_filter, hsame, hne]

theorem settle_removes_slot (frame : SessionFrame) (id : Nat) :
    ∀ slot ∈ (frame.settle id).slots, slot.id ≠ id := by
  intro slot hslot
  have hfilter := List.mem_filter.mp hslot
  simpa using hfilter.2

theorem settle_removes_turn (frame : SessionFrame) (id : Nat) :
    ∀ turn ∈ (frame.settle id).turns, turn.opportunity ≠ id := by
  intro turn hturn
  have hfilter := List.mem_filter.mp hturn
  simpa using hfilter.2

theorem settled_opportunity_refuses_act (frame : SessionFrame) (id : Nat)
    (request : ActRequest) (hid : request.opportunity = id) :
    ¬ (frame.settle id).canQueueAct request := by
  intro h
  rcases h with ⟨_, _, _, ⟨slot, hslot, hfields⟩⟩
  have hnot := settle_removes_slot frame id slot hslot
  exact hnot (hfields.1.trans hid)

theorem settle_preserves_opportunity_counter (frame : SessionFrame) (id : Nat) :
    (frame.settle id).nextOpportunity = frame.nextOpportunity := rfl

theorem checkpoint_restore_frame (frame : SessionFrame) :
    SessionFrame.restore frame.checkpoint = frame := by
  cases frame
  rfl

theorem checkpoint_restore_selected_suffix (frame : SessionFrame) (input : IngressRecord) :
    (SessionFrame.restore frame.checkpoint).consumeSelectedInput input =
      frame.consumeSelectedInput input := by
  rw [checkpoint_restore_frame]

def frameWithPending : SessionFrame :=
  let input : IngressRecord := ⟨⟨0, 0⟩, 1, 0⟩
  { admission := ⟨⟨0, 0⟩, 1⟩
    position := 0
    nextOpportunity := 1
    pendingInputs := [input]
    inputLog := [input]
    controls := []
    slots := []
    turns := []
    decisions := []
    paused := false }

theorem dropping_pending_inputs_breaks_restore_frame :
    SessionFrame.restore (SessionCheckpoint.dropPendingInputs frameWithPending.checkpoint) ≠
      frameWithPending := by
  intro h
  have hpending := congrArg SessionFrame.pendingInputs h
  simp [SessionFrame.restore, SessionFrame.checkpoint, SessionCheckpoint.dropPendingInputs,
    frameWithPending] at hpending

end Aincrad.Time
