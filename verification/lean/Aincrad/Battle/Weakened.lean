import Aincrad.Battle.Theorems
import Aincrad.Battle.FightTheorems

/-!
Deliberately weakened models. Each one drops a clause of the real model and the
statement it would have to keep; the theorem here exhibits the cheapest case the real
statement tells apart. This module is not registered: it exists to show that the
registered statements have discriminating power. Each weakened rule is also planted as a
production mutation (`verification/corpus/mutations`) and detected by conformance.
-/

namespace Aincrad.Battle

/-- The old forest-only admission rule ignored references into pack tables. -/
def weakAdmitForestOnly (pk : Pack) : Bool := pk.body.wellFormed

/-- A dangling slot is admitted by the forest-only rule and refused by the hardened rule. -/
theorem weak_admission_accepts_dangling_slot :
    weakAdmitForestOnly danglingSlotPack = true ∧
    admit danglingSlotPack [] = some (.body .invalidSlotReference) := by decide

/-- Survival by the vital-tag shortcut: any gone part carrying the vital tag ends the body.
It ignores survival groups. -/
def weakSurvivalLost (b : BodyDef) (vital : Option Nat) (c : Conds) : Bool :=
  (List.range b.size).any fun i =>
    ((b.part? i).any fun d => vital.any (fun v => d.tags.contains v)) && c.at i = .gone

/-- One of two redundant vital heads lost: the shortcut kills, the real rule does not. -/
theorem weak_survival_kills_a_redundant_head :
    weakSurvivalLost twoHeads (some 1) [.sound, .gone, .sound] = true ∧
    survivalLost twoHeads (some 1) [.sound, .gone, .sound] = false := by decide

/-- A loss without the subtree: only the named part is set. -/
def weakLose (f : Fighter) (part : Nat) : Fighter :=
  modPart f part fun p => { p with cond := .gone }

/-- Without the subtree rule a vital head survives the loss of its nonvital neck. -/
theorem weak_loss_leaves_the_head :
    (weakLose (freshFighter 3) 1).cond 2 = .sound ∧
    (setCondition (bodyPack neckBody (some 1)) (freshFighter 3) 1 .gone).1.cond 2 = .gone := by
  decide

/-- Wound compatibility without the tissue test. -/
def weakCandidates (pk : Pack) (made : Bool) (ch : Nat) (depth : Int) : List Nat :=
  if made then [] else
  (List.range pk.wounds.length).filter fun w =>
    match pk.wounds[w]? with
    | none => false
    | some d => (d.channels.isEmpty || d.channels.contains ch) &&
        decide (d.depthMin ≤ depth) && decide (depth ≤ d.depthMax)

/-- Without the tissue test a bone fracture lands on a vine. -/
theorem weak_wound_accepted_on_a_vine :
    weakCandidates fracturePack false 1 700 = [0] ∧
    candidates fracturePack vinePart false 1 700 = [] := by decide

/-- Applying a loss with no monotonicity guard: the condition is set and logged again. -/
def weakSet (f : Fighter) (part : Nat) : Fighter × List Ev :=
  (modPart f part fun p => { p with cond := .gone }, [Ev.condChanged f.id part (f.cond part) .gone])

/-- A part that is already gone is consumed again without the guard. -/
theorem weak_destroy_twice_is_twice :
    let once := weakSet (freshFighter 3) 1
    (weakSet once.1 1).2 ≠ [] ∧
    setCondition (bodyPack neckBody (some 1)) once.1 1 .gone = (once.1, []) := by decide

/-- Bleeding without the liveness test: a wound bleeds whether or not its part is on. -/
def weakWoundBleed (pk : Pack) (f : Fighter) : Int :=
  f.wounds.foldl (fun acc w =>
    match pk.wounds[w.wound]? with
    | none => acc
    | some d => if 0 < d.bleed && !w.treated then acc + d.bleed else acc) 0

theorem weak_bleed_from_detached_tissue :
    let g := (setCondition bleedPack woundedNeck 1 .gone).1
    weakWoundBleed bleedPack { g with wounds := woundedNeck.wounds } = 5 ∧ woundBleed bleedPack g = 0 := by
  decide

/-- Extraction without a ledger: any detached, gone injury yields every time. -/
def weakExtract (i : CarriedInjury) : Bool := i.eligible

def severedInjury : CarriedInjury :=
  { id := 4, bled := 0, condition := .gone, damage := 0, detached := true, care := 0,
    part := 1, wound := none, severity := 3, permanent := true, treated := false,
    prosthetic := none }

theorem weak_extraction_repeats :
    weakExtract severedInjury = true ∧
    ∃ l, extract { consumed := [] } severedInjury = some l ∧ extract l severedInjury = none := by
  refine ⟨rfl, { consumed := [4] }, ?_, ?_⟩ <;> decide

/-- A draw that ignores how many hands the weapon takes. -/
def weakDrawable (pk : Pack) (f : Fighter) (eq : Nat) : Bool :=
  match pk.equip? eq, pk.grip with
  | some e, some gr => e.isWeapon && decide (0 < (drawHands pk f 1 gr).length)
  | _, _ => false

/-- With one working hand the weakened draw takes the two-handed weapon the real rule refuses. -/
theorem weak_draw_ignores_hands :
    weakDrawable handsPack oneHand 1 = true ∧ (drawEquipment handsPack oneHand 1).isNone = true := by
  decide +kernel

/-- A next fight built from the carryover that forgets the bleeding clock and the care
already given: the body heals by being carried. -/
def weakReenter (pk : Pack) (f : Fighter) : ActorInit :=
  let a := reenter pk f
  { a with injuries := a.injuries.map fun i => { i with bled := 0, care := 0 } }

theorem weak_carryover_heals :
    (enterFighter maimedPack (weakReenter maimedPack maimed)).wounds ≠ maimed.wounds ∧
    (enterFighter maimedPack (reenter maimedPack maimed)).wounds = maimed.wounds := by
  decide +kernel

/-- A hit location that falls back to the weighted draw when the chosen part cannot be
struck: the head-target fallback to the torso. -/
def weakLocate (eligible : Bool) (chosen : Nat) (weighted : List Nat) : Option Nat :=
  if eligible then some chosen else weighted.head?

/-- A gone head with a torso still weighted: the weakened rule lands on the torso, the real
one finds nothing. -/
theorem weak_locate_falls_back_to_the_torso :
    weakLocate false 2 [0] = some 0 ∧
    (if (false : Bool) = true then some 2 else (none : Option Nat)) = none := by decide

/-- A tide rule with no surge floor: the surviving side only gains a step. -/
def weakTideShift (step _surging bound relative sign : Int) : Int :=
  (min (relative + step) bound - relative) * sign

theorem weak_tide_has_no_surge :
    weakTideShift 25 75 100 0 1 = 25 ∧ tideShift 25 75 100 0 1 = 75 := by decide

/-- A fall path that records death and removes the fighter but skips the decisive event
and tide rule. -/
def weakFDieWithoutMilestone (fp : FightPack) (s : FS) (a : Nat) : FS :=
  match s.fs[a]?, s.fx? a with
  | some f, some x =>
    if f.life = .dead then s
    else
      let (g, es) := die fp.pk f
      let s := s.setFighter a g
      let s := { s with evs := s.evs ++ s.annotate a es,
                        deaths := s.deaths ++ [(f.id, x.lastAttacker.map fun k => s.actorId k)] }
      s.removeFromFight fp a
  | _, _ => s

/-- The weakened death remains nonvacuous but omits both outputs required of a decisive
fall; the composed model witness records them. -/
theorem weak_decisive_fall_omits_milestone_and_tide :
    let weak := weakFDieWithoutMilestone decisiveFallPack decisiveFallWitness 1
    weak.life 1 = .dead ∧
    weak.tide = decisiveFallWitness.tide ∧
    weak.evs = [.died 1 (-1), .anat (.anatomy 1 decisiveFallSummary)] ∧
    decisiveFallOutcome.evs.contains (.bossDefeated 1 (-1) 1) = true ∧
    decisiveFallOutcome.tide = 75 := by
  decide

/-- The old readiness rule reopened every active clock without checking whether its anchor
had been crippled or lost. -/
def weakReadyWithoutAnchor (fp : FightPack) (s : FS) (a c gen : Nat) : FS :=
  match (s.fx? a).bind (·.clock? c), s.fs[a]? with
  | some k, some f =>
    if k.generation != gen || f.life != .active then s
    else
      let s := s.modClock a c fun k => { k with phase := .idle, action := none }
      { s with pending := some (a, c) }
  | _, _ => s

/-- Removing the anchor guard lets the controller start an action from a lost source. -/
theorem weak_ready_starts_from_lost_anchor :
    let lost := FS.fSetCondition sourceLossPack sourceLossStartupState 0 none 0 .crippled
    let ready := weakReadyWithoutAnchor sourceLossPack lost 0 0 1
    (FS.ready sourceLossPack lost 0 0 1).pending = none ∧
      ready.pending = some (0, 0) ∧
      match ready.submit sourceLossPack sourceLossSubmit with
      | .error _ => False
      | .ok begun =>
        ((begun.fx? 0).bind (·.clock? 0)).any fun k =>
          (k.phase = .startup && k.action.any fun act => act.ability = 0) = true := by
  refine ⟨lost_anchor_cancels_and_blocks_future_start.2.2, by decide, ?_⟩
  rfl

end Aincrad.Battle

