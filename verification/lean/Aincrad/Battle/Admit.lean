import Aincrad.Battle.Step

/-!
Admission: what the engine accepts into a fight, and the carryover a fight hands back.

Admission states the faults of the body (BTL-01), of carried gear mounts (BTL-13) and of
carried injuries (BTL-14), in the order the engine's validators report them. Carryover is
what the world reads after a fight: the injuries that identify what was lost, and the
equipment that came back or was dropped.
-/

namespace Aincrad.Battle

inductive Refusal where
  | body (f : BodyDef.Fault)
  | prostheticFitsNothing
  | duplicateActor
  | invalidMount
  | invalidInjury
  | duplicateInjury
  deriving DecidableEq, Repr

def Refusal.id : Refusal → String
  | .body f => f.id
  | .prostheticFitsNothing => "prosthetic-fits-nothing"
  | .duplicateActor => "duplicate-actor"
  | .invalidMount => "invalid-mount"
  | .invalidInjury => "invalid-injury"
  | .duplicateInjury => "duplicate-injury"

def uniqueNat (l : List Nat) : Bool :=
  (List.range l.length).all fun i => !((l.drop (i + 1)).contains (l.getD i 0))

/-- A carried piece must be known equipment in a known slot, unbroken, and, where it
names a part, on a part of the body that offers that slot. -/
def GearInit.fits (pk : Pack) (g : GearInit) : Bool :=
  decide (g.def_ < pk.equipment.length) && decide (g.slot < pk.slots.length) &&
    decide (0 ≤ g.integrity) &&
    g.part.all fun p =>
      match pk.body.part? p with
      | none => false
      | some d => d.slots.contains g.slot

/-- A carried injury must name a part of the body, known wound and made-part kinds, a
made part that fits the part's tags, and a non-negative damage. -/
def InjuryInit.fits (pk : Pack) (i : InjuryInit) : Bool :=
  match pk.body.part? i.part with
  | none => false
  | some d =>
    i.wound.all (fun w => decide (w < pk.wounds.length)) &&
    i.prosthetic.all (fun x =>
      match pk.prosthetics[x]? with
      | none => false
      | some p => p.partTags.all d.tags.contains) &&
    decide (0 ≤ i.damage)

def admit (pk : Pack) (actors : List ActorInit) : Option Refusal :=
  match pk.body.firstFault with
  | some f => some (.body f)
  | none =>
    if !(pk.prosthetics.all fun x =>
        pk.body.parts.any fun d => x.partTags.all d.tags.contains) then some .prostheticFitsNothing
    else if !uniqueNat (actors.map (·.id)) then some .duplicateActor
    else
      actors.findSome? fun a =>
        if !(a.equipment.all (·.fits pk)) then some .invalidMount
        else if !(a.injuries.all (·.fits pk)) then some .invalidInjury
        else if !uniqueNat (a.injuries.map (·.id)) then some .duplicateInjury
        else none

/-! ### Carryover (`current_projection`) -/

structure CarriedInjury where
  id : Nat
  bled : Nat
  condition : Cond
  damage : Int
  detached : Bool
  care : Nat
  part : Nat
  wound : Option Nat
  severity : Nat
  permanent : Bool
  treated : Bool
  prosthetic : Option Nat
  deriving DecidableEq, Repr

structure CarriedGear where
  def_ : Nat
  integrity : Int
  part : Option Nat
  slot : Nat
  deriving DecidableEq, Repr

structure Carryover where
  alive : Bool
  broken : List Nat
  dropped : List Nat
  equipment : List CarriedGear
  injuries : List CarriedInjury
  lostEquipment : List CarriedGear
  nextInjury : Nat
  deriving DecidableEq, Repr

/-- Injuries ordered by identity (the engine sorts the derived order, whose first key is
the identity). -/
def sortInjuries (l : List CarriedInjury) : List CarriedInjury :=
  l.mergeSort fun a b => decide (a.id ≤ b.id)

def carryover (pk : Pack) (f : Fighter) : Carryover :=
  let wounds : List CarriedInjury := f.wounds.filterMap fun w =>
    (pk.wounds[w.wound]?).map fun d =>
      let p := f.part w.part
      { id := w.id, bled := w.bled,
        condition := if p.prosthetic.isSome then .gone else p.cond,
        damage := p.damage, detached := p.detached, care := w.care, part := w.part,
        wound := some w.wound, severity := w.severity, permanent := d.permanent,
        treated := w.treated, prosthetic := none }
  let structural : List CarriedInjury := (List.range pk.body.size).filterMap fun i =>
    let s := f.part i
    let topmost := !((pk.body.parent i).any fun p =>
      (f.part p).cond = .gone || (f.part p).prosthetic.isSome)
    let worn := s.prosthetic.filter fun _ => s.cond != .gone
    match s.injury with
    | some id =>
      if topmost && (s.cond = .gone || worn.isSome) then
        some { id, bled := 0, condition := s.cond, damage := s.damage, detached := s.detached,
               care := 0, part := i, wound := none, severity := 3, permanent := true,
               treated := s.bound, prosthetic := worn }
      else none
    | none => none
  let known := wounds ++ structural
  let hurt : List CarriedInjury := (List.range pk.body.size).filterMap fun i =>
    let s := f.part i
    match s.injury with
    | some id =>
      if s.cond != .gone && (s.cond != .sound || 0 < s.damage) && !(known.any (·.id = id)) then
        some { id, bled := 0, condition := s.cond, damage := s.damage, detached := false,
               care := 0, part := i, wound := none, severity := 1, permanent := false,
               treated := true, prosthetic := none }
      else none
    | none => none
  let natural (g : Gear) : Bool := (pk.equip? g.def_).any (·.natural)
  let carried (g : Gear) : CarriedGear :=
    { def_ := g.def_, integrity := g.integrity, part := g.part, slot := g.slot }
  { alive := f.life != .dead,
    broken := (List.range pk.body.size).filter fun i => 2 ≤ (f.cond i).rank,
    dropped := (f.gear.filter fun g => g.lost && !natural g).map (·.slot),
    equipment := (f.gear.filter fun g => !g.lost && !natural g).map carried,
    injuries := sortInjuries (known ++ hurt),
    lostEquipment := (f.gear.filter fun g => g.lost && !natural g).map carried,
    nextInjury := f.nextInjury }

end Aincrad.Battle
