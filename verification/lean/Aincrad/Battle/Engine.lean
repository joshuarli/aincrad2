import Aincrad.Battle.Survival

/-!
The anatomy, injury and equipment transitions of one fight under `reference-v1`:
the engine's `enter`, `refresh`, `set_condition`, `wound`, `settle`, the scripted
wound, sever, draw, rearm, treat and strike effects, the upkeep bleed and the two
world-ordered boundary inputs the public API exposes.

Scope. The state is the anatomical slice of `Battle::state()`: each part's condition,
damage, detachment, injury identity, prosthetic and binding; each wound; each piece of
gear; vitality and blood; the derived capacities, hands and anatomy summary. What is
left out (statuses, nerve, morale, the queue, attribution, the decisive-defeat tide) is
listed in the extraction register. The end of the fight is outside this tranche: a state
in which fewer than two sides have an active combatant is reported as `unsupported`.
-/

namespace Aincrad.Battle

/-- One wound kind (`WoundDef`). -/
structure WoundDef where
  bleed : Int
  channels : List Nat
  clots : Nat
  cripples : Bool
  destroys : Bool
  depthMax : Int
  depthMin : Int
  impairs : List Nat
  partTags : List Nat
  penalty : Int
  permanent : Bool
  severity : Nat
  tissues : List Nat
  treatTags : List Nat
  weight : Nat
  deriving DecidableEq, Repr

/-- A made part (`ProstheticDef`). -/
structure ProstDef where
  capacities : List (Nat × Int)
  integrity : Int
  partTags : List Nat
  deriving DecidableEq, Repr

inductive EquipKind where
  | weapon (hands : Nat)
  | armor
  deriving DecidableEq, Repr

structure EquipDef where
  kind : EquipKind
  natural : Bool
  slot : Nat
  integrity : Int
  deriving DecidableEq, Repr

/-- The authored rules a fight runs under. Names carry the few meanings the engine reads
by string: tissue `blood`, tag `treat:bleed`, channel `slash`, slots `main-hand`,
`off-hand` and `belt`, capacity `vision`, tags `head` and `eye`. -/
structure Pack where
  tags : List String
  slots : List String
  capacities : List String
  channels : List (String × Int)
  grip : Option Nat
  limb : Option Nat
  vital : Option Nat
  capWounded : Int
  capCrippled : Int
  vitalityMax : Int
  bloodMax : Option Int
  bulk : Int
  downed : Bool
  natural : List Nat
  body : BodyDef
  wounds : List WoundDef
  prosthetics : List ProstDef
  equipment : List EquipDef
  deriving DecidableEq, Repr

inductive PackBodyFault where
  | partCount | stumpRule | invalidTagReference | danglingParent | nonpositiveIntegrity
  | invalidCapacityReference | negativeCapacityContribution | invalidSlotReference
  | cyclicAttachment
  deriving DecidableEq, Repr

def PackBodyFault.id : PackBodyFault → String
  | .partCount => "part-count"
  | .stumpRule => "stump-rule"
  | .invalidTagReference => "invalid-tag-reference"
  | .danglingParent => "dangling-parent"
  | .nonpositiveIntegrity => "nonpositive-integrity"
  | .invalidCapacityReference => "invalid-capacity-reference"
  | .negativeCapacityContribution => "negative-capacity-contribution"
  | .invalidSlotReference => "invalid-slot-reference"
  | .cyclicAttachment => "cyclic-attachment"

namespace Pack

def partTagsValid (pk : Pack) (p : PartDef) : Bool :=
  p.tags.all (fun t => decide (t < pk.tags.length)) &&
  p.tissues.all (fun t => decide (t < pk.tags.length)) &&
  p.survival.all (fun t => decide (t < pk.tags.length))

def partCapacityRefsValid (pk : Pack) (p : PartDef) : Bool :=
  p.capacities.all (fun (c, _) => decide (c < pk.capacities.length))

def partCapacityAmountsValid (p : PartDef) : Bool :=
  p.capacities.all (fun (_, amount) => decide (0 ≤ amount))

def partSlotsValid (pk : Pack) (p : PartDef) : Bool :=
  p.slots.all (fun s => decide (s < pk.slots.length))

def bodyPartFault (pk : Pack) (p : PartDef) : Option PackBodyFault :=
  if !pk.partTagsValid p then some .invalidTagReference
  else if p.parent.any (fun parent => decide (pk.body.size ≤ parent)) then
    some .danglingParent
  else if p.integrity ≤ 0 then some .nonpositiveIntegrity
  else if !pk.partCapacityRefsValid p then some .invalidCapacityReference
  else if !partCapacityAmountsValid p then some .negativeCapacityContribution
  else if !pk.partSlotsValid p then some .invalidSlotReference
  else none

def bodyTagsValid (pk : Pack) : Bool :=
  !(pk.body.stumpTreat.any (fun t => !(decide (t < pk.tags.length)))) &&
    pk.body.parts.all (pk.partTagsValid)

def bodyCapacitiesValid (pk : Pack) : Bool :=
  pk.body.parts.all fun p => pk.partCapacityRefsValid p && partCapacityAmountsValid p

def bodySlotsValid (pk : Pack) : Bool :=
  pk.body.parts.all (pk.partSlotsValid)

def bodyPartsFault (pk : Pack) : Option PackBodyFault :=
  pk.body.parts.findSome? (pk.bodyPartFault)

/-- The body-local portion of pack admission represented by this model. It checks the
same ordered references used by the runtime body validator, plus structural constraints
on each part. Pack names, generated name tags, capacity totals and checked contact-weight
arithmetic are not represented by `PartDef`/`Pack` and are not claimed here. -/
def bodyFault (pk : Pack) : Option PackBodyFault :=
  let b := pk.body
  if b.size = 0 || 64 < b.size then some .partCount
  else if b.stumpBleed < 0 || ((b.stumpBleed > 0) != b.stumpTreat.isSome) then
    some .stumpRule
  else if b.stumpTreat.any (fun t => !(decide (t < pk.tags.length))) then
    some .invalidTagReference
  else match pk.bodyPartsFault with
    | some fault => some fault
    | none => if b.acyclic then none else some .cyclicAttachment

def bodyReferencesValid (pk : Pack) : Bool :=
  pk.bodyTagsValid && pk.bodyCapacitiesValid && pk.bodySlotsValid

/-- A clear per-part validation result establishes every modeled table reference and
capacity contribution for that part. -/
theorem bodyPartFault_none_implies_references_valid (pk : Pack) (p : PartDef)
    (h : pk.bodyPartFault p = none) :
    pk.partTagsValid p = true ∧ pk.partCapacityRefsValid p = true ∧
    partCapacityAmountsValid p = true ∧ pk.partSlotsValid p = true := by
  simp only [bodyPartFault] at h
  cases ht : pk.partTagsValid p <;>
    cases hp : p.parent.any (fun parent => decide (pk.body.size ≤ parent)) <;>
    by_cases hi : p.integrity ≤ 0 <;>
    cases hc : pk.partCapacityRefsValid p <;>
    cases ha : partCapacityAmountsValid p <;>
    cases hs : pk.partSlotsValid p <;>
    simp_all

theorem bodyFault_none_implies_references_valid (pk : Pack)
    (h : pk.bodyFault = none) : pk.bodyReferencesValid = true := by
  unfold bodyFault at h
  by_cases hcount : pk.body.size = 0 || 64 < pk.body.size
  · simp [hcount] at h
  · by_cases hstump : pk.body.stumpBleed < 0 ||
        ((pk.body.stumpBleed > 0) != pk.body.stumpTreat.isSome)
    · simp [hcount, hstump] at h
    · by_cases htag : pk.body.stumpTreat.any (fun t => !(decide (t < pk.tags.length)))
      · simp [hcount, hstump, htag] at h
      · cases hp : pk.bodyPartsFault with
        | some fault => simp [hcount, hstump, htag, hp] at h
        | none =>
          have hparts := List.findSome?_eq_none_iff.mp hp
          unfold bodyReferencesValid bodyTagsValid bodyCapacitiesValid bodySlotsValid
          simp only [Bool.and_eq_true, List.all_eq_true]
          simp [htag]
          refine ⟨⟨?_, ?_⟩, ?_⟩
          · intro p hp
            exact (bodyPartFault_none_implies_references_valid pk p (hparts p hp)).1
          · intro p hp
            have refs := bodyPartFault_none_implies_references_valid pk p (hparts p hp)
            exact ⟨refs.2.1, refs.2.2.1⟩
          · intro p hp
            exact (bodyPartFault_none_implies_references_valid pk p (hparts p hp)).2.2.2

end Pack

inductive Life where
  | active | downed | dead | fled | surrendered
  deriving DecidableEq, Repr

structure PartState where
  injury : Option Nat := none
  detached : Bool := false
  damage : Int := 0
  cond : Cond := .sound
  prosthetic : Option Nat := none
  bound : Bool := false
  deriving DecidableEq, Repr, Inhabited

structure WoundState where
  id : Nat
  part : Nat
  wound : Nat
  severity : Nat
  care : Nat
  treated : Bool
  bled : Nat
  deriving DecidableEq, Repr

structure Gear where
  def_ : Nat
  slot : Nat
  part : Option Nat
  lost : Bool
  dropped : Bool
  usable : Bool
  grips : Nat
  integrity : Int
  deriving DecidableEq, Repr

structure Summary where
  liveHeads : Nat
  workingHeads : Nat
  liveEyes : Nat
  workingEyes : Nat
  sight : Bool
  deriving DecidableEq, Repr

structure Fighter where
  id : Nat
  side : Nat
  life : Life
  nextInjury : Nat
  parts : List PartState
  wounds : List WoundState
  gear : List Gear
  vitality : Int
  blood : Option Int
  hands : Nat
  capacities : List Int
  anatomy : Option Summary
  deriving DecidableEq, Repr

/-- Anatomical events, in the order the engine logs them. `by` is not modeled. -/
inductive Ev where
  | woundCreated (actor part wound severity : Nat)
  | condChanged (actor part : Nat) (from_ to : Cond)
  | severed (actor part : Nat)
  | destroyed (actor part : Nat)
  | dropped (actor equipment slot : Nat)
  | drawn (actor equipment part : Nat)
  | recovered (actor equipment part : Nat)
  | damage (actor : Nat) (amount : Int) (channel : Nat) (part : Int) (vitality : Int)
  | treated (actor : Nat) (part wound : Int)
  | died (actor : Nat)
  | downedEv (actor : Nat)
  | anatomy (actor : Nat) (s : Summary)
  deriving DecidableEq, Repr

structure World where
  fighters : List Fighter
  /-- The last tick an advance reached; `-1` before any. -/
  horizon : Int
  deriving DecidableEq, Repr

/-- A world and the events logged since the last report. -/
structure Run where
  w : World
  evs : List Ev

/-- A step the model does not state, with the feature it lacks. -/
abbrev Out := Except String Run

/-! ### Reading -/

def Fighter.part (f : Fighter) (i : Nat) : PartState := f.parts.getD i default

def Fighter.cond (f : Fighter) (i : Nat) : Cond := (f.part i).cond

def Fighter.conds (f : Fighter) : Conds := f.parts.map (·.cond)

def Pack.nameIdx (pk : Pack) (names : List String) (n : String) : Nat → Bool :=
  fun i => names[i]? == some n

/-- A tag index carries the name `n`. -/
def Pack.tagIs (pk : Pack) (t : Nat) (n : String) : Bool := pk.tags[t]? == some n

def Pack.slotIs (pk : Pack) (s : Nat) (n : String) : Bool := pk.slots[s]? == some n

def Pack.partHasTagNamed (pk : Pack) (i : Nat) (n : String) : Bool :=
  ((pk.body.part? i).map (·.tags)).any fun ts => ts.any fun t => pk.tagIs t n

def Fighter.eff (f : Fighter) (pk : Pack) (i : Nat) : Cond :=
  effective pk.body pk.limb f.conds i

def popcount (n : Nat) : Nat :=
  (List.range 64).foldl (fun acc b => if n / 2 ^ b % 2 = 1 then acc + 1 else acc) 0

def bit (i : Nat) : Nat := 2 ^ i

def hasBit (mask i : Nat) : Bool := mask / 2 ^ i % 2 = 1

/-! ### Capacity, hands, gear usability (`stats.rs`) -/

/-- One wound's share of the penalty on a capacity of a part: wounds hanging above or at
the part count, made parts take none, and a wound that names the capacities it impairs
counts only for those. -/
def penaltyStep (pk : Pack) (f : Fighter) (i cap : Nat) (acc : Int) (w : WoundState) : Int :=
  match pk.wounds[w.wound]? with
  | none => acc
  | some d =>
    if (f.part w.part).prosthetic.isNone && pk.body.hangsFrom w.part i
        && (d.impairs.isEmpty || d.impairs.contains cap) then acc + d.penalty else acc

def woundPenalty (pk : Pack) (f : Fighter) (i cap : Nat) : Int :=
  max 0 (min 1000 (f.wounds.foldl (penaltyStep pk f i cap) 0))

def localCapacity (pk : Pack) (f : Fighter) (i cap : Nat) : Int :=
  let keep : Int :=
    match f.eff pk i with
    | .sound => 1000 | .wounded => pk.capWounded | .crippled => pk.capCrippled | .gone => 0
  let base : Int := ((pk.body.part? i).bind fun d => (d.capacities.find? (·.1 = cap)).map (·.2)).getD 0
  let restored : Int :=
    match (f.part i).prosthetic with
    | none => 1000
    | some x => ((pk.prosthetics[x]?).bind fun p => (p.capacities.find? (·.1 = cap)).map (·.2)).getD 0
  pm (pm (pm base keep) (max 0 (1000 - woundPenalty pk f i cap))) restored

def partHasGrip (pk : Pack) (i g : Nat) : Bool :=
  ((pk.body.part? i).map (·.capacities)).any fun cs => cs.any fun (c, a) => c = g && a > 0

/-- A part that can close a hand: grip authored on it, not crippled by itself or what it
hangs from, and some grip left after wounds. -/
def canGrip (pk : Pack) (f : Fighter) (g i : Nat) : Bool :=
  partHasGrip pk i g && (f.eff pk i).rank < 2 && decide (0 < localCapacity pk f i g)

def handCount (pk : Pack) (f : Fighter) : Nat :=
  match pk.grip with
  | none => 255
  | some g => ((List.range pk.body.size).filter (canGrip pk f g)).length

def Pack.equip? (pk : Pack) (d : Nat) : Option EquipDef := pk.equipment[d]?

def EquipDef.isWeapon (e : EquipDef) : Bool := match e.kind with | .weapon _ => true | .armor => false

def EquipDef.hands (e : EquipDef) : Nat := match e.kind with | .weapon h => h | .armor => 0

/-- Recomputes the usability and grips of every piece of gear in order: an armor piece in
a hand slot holds its hand; a carried weapon claims its mount and as many further working
hands as it needs, and is unusable when it cannot. -/
def refreshGear (pk : Pack) (f : Fighter) : List Gear :=
  let holding : List Bool := f.gear.map fun g =>
    match pk.equip? g.def_ with
    | none => false
    | some e =>
      !e.natural && !e.isWeapon && (pk.slotIs g.slot "main-hand" || pk.slotIs g.slot "off-hand")
        && g.part.any fun p => (f.eff pk p).rank < 2 && pk.grip.all fun gr => decide (0 < localCapacity pk f p gr)
  let allocated0 : Nat :=
    (f.gear.zip holding).foldl (fun acc (g, h) =>
      if !g.lost && h then (match g.part with | some p => acc ||| bit p | none => acc) else acc) 0
  let step (st : List Gear × Nat) (gh : Gear × Bool) : List Gear × Nat :=
    let (done, allocated) := st
    let (g, h) := gh
    match pk.equip? g.def_ with
    | none => (done ++ [g], allocated)
    | some e =>
      let mounted := g.part.all fun p => (f.eff pk p).rank < 2
      let inHand := e.natural || !e.isWeapon || pk.grip.all fun gr =>
        g.part.any fun p => partHasGrip pk p gr
      let usable0 := !g.lost && mounted && inHand &&
        g.part.all fun p => e.natural || !e.isWeapon || pk.grip.all fun gr => decide (0 < localCapacity pk f p gr)
      let grips0 : Nat := if usable0 && h then (g.part.map bit).getD 0 else 0
      let (usable, grips) : Bool × Nat :=
        match pk.grip with
        | some gr =>
          if usable0 && !e.natural && e.isWeapon then
            let grips1 := (g.part.map bit).getD grips0
            if grips1 &&& allocated != 0 then (false, grips1)
            else
              let need := max e.hands 1
              let grips2 := (List.range pk.body.size).foldl (fun gs p =>
                  if need ≤ popcount gs then gs
                  else if (allocated ||| gs) &&& bit p = 0 && (f.eff pk p).rank < 2
                      && decide (0 < localCapacity pk f p gr) then gs ||| bit p else gs) grips1
              (decide (need ≤ popcount grips2), grips2)
          else (usable0, grips0)
        | none => (usable0, grips0)
      let grips' := if usable then grips else 0
      let allocated' := if usable then allocated ||| grips else allocated
      (done ++ [{ g with usable := usable, grips := grips' }], allocated')
  ((f.gear.zip holding).foldl step ([], allocated0)).1

/-! ### Anatomy summary (`record_anatomy`) -/

def Fighter.visual (f : Fighter) (pk : Pack) : Bool :=
  match (pk.capacities.zip (List.range pk.capacities.length)).find? (·.1 = "vision") with
  | none => true
  | some (_, v) => decide (0 < f.capacities.getD v 0)

def summarize (pk : Pack) (f : Fighter) : Summary :=
  let count (name : String) (working : Bool) : Nat :=
    ((List.range pk.body.size).filter fun i =>
      pk.partHasTagNamed i name && f.eff pk i != .gone &&
        (!working || (f.life != .dead && (f.eff pk i).rank < 2))).length
  { liveHeads := count "head" false, workingHeads := count "head" true,
    liveEyes := count "eye" false, workingEyes := count "eye" true,
    sight := f.life != .dead && f.visual pk }

def recordAnatomy (pk : Pack) (f : Fighter) : Fighter × List Ev :=
  let s := summarize pk f
  if f.anatomy = some s then (f, []) else ({ f with anatomy := some s }, [.anatomy f.id s])

def refresh (pk : Pack) (f : Fighter) : Fighter × List Ev :=
  let caps : List Int := (List.range pk.capacities.length).map fun c =>
    (List.range pk.body.size).foldl (fun acc i =>
      match pk.body.part? i with
      | none => acc
      | some d => d.capacities.foldl (fun a (c', _) => if c' = c then a + localCapacity pk f i c else a) acc) 0
  let f1 := { f with capacities := caps }
  let f2 := { f1 with hands := handCount pk f1 }
  let f3 := { f2 with gear := refreshGear pk f2 }
  recordAnatomy pk f3

/-! ### Entering a fight with carried injuries and gear -/

structure GearInit where
  def_ : Nat
  integrity : Int
  part : Option Nat
  slot : Nat
  deriving DecidableEq, Repr

structure InjuryInit where
  bled : Nat
  care : Nat
  condition : Cond
  damage : Int
  detached : Bool
  id : Nat
  part : Nat
  permanent : Bool
  prosthetic : Option Nat
  severity : Nat
  treated : Bool
  wound : Option Nat
  deriving DecidableEq, Repr

structure ActorInit where
  id : Nat
  side : Nat
  nextInjury : Nat
  vitality : Option Int
  equipment : List GearInit
  injuries : List InjuryInit
  deriving DecidableEq, Repr

def setAt {α : Type} (l : List α) (i : Nat) (a : α) : List α := l.set i a

def modPart (f : Fighter) (i : Nat) (g : PartState → PartState) : Fighter :=
  { f with parts := setAt f.parts i (g (f.part i)) }

/-- The structural state a carried injury list leaves on a fresh body (`enter`): the worse
condition and the greater damage win, detachment is the last injury's, a lost part takes
everything below it, and a made part stands for what hangs below. Returns the parts, the
wounds and the next injury identity. -/
def enterParts (pk : Pack) (a : ActorInit) : List PartState × List WoundState × Nat :=
  let n := pk.body.size
  let next0 := a.injuries.foldl (fun m i => max m (i.id + 1)) a.nextInjury
  let parts0 : List PartState := List.replicate n default
  let (parts1, wounds) := a.injuries.foldl
    (fun (st : List PartState × List WoundState) (i : InjuryInit) =>
      let (ps, ws) := st
      let cur := ps.getD i.part default
      let p1 : PartState :=
        { cur with cond := cur.cond.worse i.condition, damage := max cur.damage i.damage,
                   detached := i.detached }
      let p2 := if i.wound.isNone then { p1 with injury := some i.id } else p1
      match i.wound, i.prosthetic with
      | none, none =>
        if i.permanent then (setAt ps i.part { p2 with cond := .gone, bound := i.treated }, ws)
        else (setAt ps i.part p2, ws)
      | none, some x =>
        (setAt ps i.part { p2 with prosthetic := some x, cond := .sound, damage := 0,
                                    detached := false, bound := true }, ws)
      | some w, _ =>
        let d := (pk.wounds[w]?)
        let p3 := match d with
          | some d =>
            let c1 := if d.cripples then p2.cond.worse .crippled else p2.cond
            { p2 with cond := if d.destroys then .gone else c1 }
          | none => p2
        (setAt ps i.part p3,
         ws ++ [{ id := i.id, part := i.part, wound := w, severity := i.severity, care := i.care,
                  treated := i.treated, bled := i.bled }]))
    (parts0, ([] : List WoundState))
  -- A missing part takes everything below it; a made part stands for what hangs below.
  let parts2 := (List.range n).foldl (fun ps _ =>
      (List.range n).foldl (fun ps c =>
        match pk.body.parent c with
        | none => ps
        | some p =>
          let pp := ps.getD p default
          let cc := ps.getD c default
          let cc := if pp.cond = .gone then { cc with cond := .gone } else cc
          let cc := if cc.prosthetic.isNone then { cc with prosthetic := pp.prosthetic } else cc
          setAt ps c cc) ps) parts1
  -- Every surviving hurt part has an injury identity.
  let (parts3, next) := (List.range n).foldl (fun (st : List PartState × Nat) c =>
      let (ps, nx) := st
      let cc := ps.getD c default
      let retired := (pk.body.parent c).any fun p =>
        (ps.getD p default).cond = .gone || (ps.getD p default).prosthetic.isSome
      if !retired && (cc.cond != .sound || 0 < cc.damage) && cc.injury.isNone then
        (setAt ps c { cc with injury := some nx }, nx + 1)
      else (ps, nx)) (parts2, next0)
  (parts3, wounds, next)

def firstSlotNamed (pk : Pack) (c : Nat) (n : String) : Option Nat :=
  ((pk.body.part? c).bind fun d => d.slots.find? (pk.slotIs · n))

/-- The first part offering a slot (`mount`). -/
def mountOf (pk : Pack) (slot : Nat) : Option Nat :=
  (List.range pk.body.size).find? fun c => ((pk.body.part? c).map (·.slots)).any (·.contains slot)

def enterGear (pk : Pack) (a : ActorInit) (parts : List PartState) : List Gear :=
  let natural : List Gear := pk.natural.foldl (fun acc d =>
    match pk.equip? d with
    | none => acc
    | some e =>
      let mounts : List (Option Nat) :=
        if e.natural && e.isWeapon then
          let found := (List.range pk.body.size).filter fun c =>
            ((pk.body.part? c).map (·.slots)).any (·.contains e.slot)
          if found.isEmpty then [none] else found.map some
        else [mountOf pk e.slot]
      acc ++ mounts.map fun p =>
        { def_ := d, slot := e.slot, part := p, lost := false, dropped := false, usable := true,
          grips := 0, integrity := e.integrity }) []
  let carried : List Gear := a.equipment.map fun g =>
    { def_ := g.def_, slot := g.slot, part := g.part.orElse fun _ => mountOf pk g.slot,
      lost := false, dropped := false, usable := true, grips := 0, integrity := g.integrity }
  (natural ++ carried).map fun g =>
    if g.part.any fun p => (parts.getD p default).cond = .gone then { g with lost := true } else g

def enterFighter (pk : Pack) (a : ActorInit) : Fighter :=
  let (parts, wounds, next) := enterParts pk a
  let blood := pk.bloodMax
  let vit : Int :=
    match a.vitality with
    | none => pk.vitalityMax
    | some v => max 0 (min pk.vitalityMax v)
  let f : Fighter :=
    { id := a.id, side := a.side, life := .active, nextInjury := next, parts, wounds,
      gear := enterGear pk a parts, vitality := vit, blood, hands := 0,
      capacities := List.replicate pk.capacities.length 0, anatomy := none }
  -- the first refresh happens before the anatomy is ready, the second records it
  let (f1, _) := refresh pk f
  (refresh pk f1).1

end Aincrad.Battle
