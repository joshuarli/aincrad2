/-!
The information channels of a battle decision. This is a policy model, not a replacement for
the engine's `CombatView`: the adapter drives the latter through `Battle::advance` and
`Battle::submit`.

Species and threat are retained for a detected target even without sight; that is recorded
reference behavior. Position, health, anatomy and telegraph detail require sight, except that
engagement reveals contact distance. A hearing-only target at unknown range remains offered
when no visible fact rules it out, as the production legal-choice builder does.
-/

namespace Aincrad.Information.BattlePolicy

structure Senses where
  visual : Bool
  hearing : Bool
  scent : Bool
  tremor : Bool
  engaged : Bool
  distance : Nat
  viewerBand : Nat
  deriving DecidableEq, Repr

inductive PartCondition where
  | sound
  | wounded
  | crippled
  | gone
  deriving DecidableEq, Repr

structure Part where
  id : Nat
  tags : List Nat
  condition : PartCondition
  concealed : Bool
  deriving DecidableEq, Repr

structure Target where
  id : Nat
  side : Nat
  species : Nat
  threat : Nat
  alive : Bool
  healthBand : Nat
  posture : Nat
  band : Nat
  parts : List Part
  sourceClock : Option Nat
  telegraph : Option Nat
  deriving DecidableEq, Repr

structure Perceived where
  id : Nat
  side : Nat
  species : Nat
  threat : Nat
  visible : Bool
  alive : Option Bool
  healthBand : Option Nat
  posture : Option Nat
  band : Option Nat
  distance : Option Nat
  parts : Option (List Part)
  sourceClock : Option Nat
  telegraph : Option Nat
  deriving DecidableEq, Repr

def detects (s : Senses) (t : Target) : Bool :=
  s.visual || s.engaged ||
    (s.hearing && s.distance ≤ 1) ||
    (s.scent && s.distance ≤ 2) ||
    (s.tremor && s.distance = 0 && t.alive)

def projectTarget (s : Senses) (t : Target) : Option Perceived :=
  if detects s t then
    some {
      id := t.id,
      side := t.side,
      species := t.species,
      threat := t.threat,
      visible := s.visual,
      alive := if s.visual then some t.alive else none,
      healthBand := if s.visual then some t.healthBand else none,
      posture := if s.visual then some t.posture else none,
      band := if s.visual then some t.band else if s.engaged then some s.viewerBand else none,
      distance := if s.visual then some s.distance else if s.engaged then some 0 else none,
      parts := if s.visual then some t.parts else none,
      sourceClock := if s.visual then t.sourceClock else none,
      telegraph := if s.visual then t.telegraph else none
    }
  else none

structure Observation where
  target : Option Perceived
  facts : List Nat
  patterns : List Nat
  deriving DecidableEq, Repr

def observe (s : Senses) (t : Target) (facts patterns : List Nat) : Observation :=
  ⟨projectTarget s t, facts, patterns⟩

/-- Equality is stated over permitted channels, not as equality of projected records. -/
def Equivalent (s : Senses) (a b : Target) : Prop :=
  a.id = b.id ∧ a.side = b.side ∧ a.species = b.species ∧ a.threat = b.threat ∧
  detects s a = detects s b ∧
  (s.visual = true →
    a.alive = b.alive ∧ a.healthBand = b.healthBand ∧ a.posture = b.posture ∧
    a.band = b.band ∧ a.parts = b.parts ∧ a.sourceClock = b.sourceClock ∧
    a.telegraph = b.telegraph)

theorem projectTarget_noninterference (s : Senses) (a b : Target)
    (h : Equivalent s a b) : projectTarget s a = projectTarget s b := by
  rcases h with ⟨hid, hside, hspecies, hthreat, hdetect, hvisual⟩
  cases hda : detects s a <;> cases hdb : detects s b
  · simp [projectTarget, hda, hdb]
  · simp [hda, hdb] at hdetect
  · simp [hda, hdb] at hdetect
  · by_cases hv : s.visual = true
    · rcases hvisual hv with ⟨halive, hhealth, hposture, hband, hparts, hclock, hcue⟩
      simp [projectTarget, hda, hdb, hv, hid, hside, hspecies, hthreat, halive,
        hhealth, hposture, hband, hparts, hclock, hcue]
    · simp [projectTarget, hda, hdb, hv, hid, hside, hspecies, hthreat]

theorem observation_noninterference (s : Senses) (a b : Target) (facts patterns : List Nat)
    (h : Equivalent s a b) : observe s a facts patterns = observe s b facts patterns := by
  have hproject := projectTarget_noninterference s a b h
  unfold observe
  rw [hproject]

def hasPart (parts : List Part) (tag : Nat) : Bool :=
  parts.any fun part => part.tags.contains tag && part.condition != .gone && !part.concealed

def canTarget (viewerSide reach : Nat) (restricted : Option Nat) (seen : Perceived) : Bool :=
  seen.side != viewerSide && seen.alive != some false &&
    (seen.distance.isNone || seen.distance.getD 0 ≤ reach) &&
    (if seen.visible then
      match restricted, seen.parts with
      | some tag, some parts => hasPart parts tag
      | _, _ => true
    else true)

def targetOffered (s : Senses) (t : Target) (viewerSide reach : Nat)
    (restricted : Option Nat) : Bool :=
  match projectTarget s t with
  | none => false
  | some seen => canTarget viewerSide reach restricted seen

theorem legal_target_noninterference (s : Senses) (a b : Target) (viewerSide reach : Nat)
    (restricted : Option Nat) (h : Equivalent s a b) :
    targetOffered s a viewerSide reach restricted =
      targetOffered s b viewerSide reach restricted := by
  have hp := projectTarget_noninterference s a b h
  simp [targetOffered, hp]

inductive PartRejection where
  | hidden
  | absent
  | lost
  | covered
  | wrongTag
  | allowed
  deriving DecidableEq, Repr

/-- The first check in production rejects a part while blind, before looking up its condition. -/
def rejectPart (visible : Bool) (parts : List Part) (part tag : Nat) : PartRejection :=
  if !visible then .hidden else
    match parts.find? (fun known => known.id == part) with
    | none => .absent
    | some known =>
      if known.concealed then .covered
      else if known.condition == .gone then .lost
      else if !known.tags.contains tag then .wrongTag
      else .allowed

theorem blindness_masks_part_rejection (partsA partsB : List Part) (part tag : Nat)
    : rejectPart false partsA part tag = rejectPart false partsB part tag := by
  simp [rejectPart]

theorem species_and_threat_are_reported_when_detected (s : Senses) (t : Target)
    (seen : Perceived) (h : projectTarget s t = some seen) :
    seen.species = t.species ∧ seen.threat = t.threat := by
  by_cases hd : detects s t
  · simp [projectTarget, hd] at h
    have hfields := h
    cases hfields
    exact ⟨rfl, rfl⟩
  · simp [projectTarget, hd] at h

theorem hearing_detects_an_adjacent_target (s : Senses) (t : Target)
    (hvisual : s.visual = false) (hhearing : s.hearing = true)
    (hdistance : s.distance = 1) : detects s t = true := by
  simp [detects, hvisual, hhearing, hdistance]

theorem hearing_off_does_not_detect_at_one (s : Senses) (t : Target)
    (hvisual : s.visual = false) (hhearing : s.hearing = false)
    (hscent : s.scent = false) (htremor : s.tremor = false)
    (hengaged : s.engaged = false) (hdistance : s.distance = 1) : detects s t = false := by
  simp [detects, hvisual, hhearing, hscent, htremor, hengaged, hdistance]

end Aincrad.Information.BattlePolicy
