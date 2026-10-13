import Aincrad.Battle.FightEngine

/-!
Entering the fight and the inputs of a controller: `advance`, `submit`, and the two
boundary events the world orders.
-/

namespace Aincrad.Battle

def FS.enter (fp : FightPack) (actors : List ActorInit) (place : List FightInit)
    (script : List FStep) : FOut := do
  let fs := actors.map (enterFighter fp.pk)
  let xs := (fs.zip (List.range fs.length)).map fun (f, i) =>
    let p := (place.getD i { band := 0, slot := 0 })
    { known := grantKnown fp f, clocks := initClocks fp, band := p.band, slot := p.slot,
      protecting := none, lastAttacker := none, attackers := [], dealt := 0, kills := 0,
      assists := 0, lastHit := false, vitalityStart := f.vitality, woundBy := [], partBy := [] }
  let s : FS := { fs, xs, now := 0, seq := 0, queue := [], pending := none, work := [], tide := 0,
                  over := false, horizon := -1, deaths := [], friendly := 0, phases := [], evs := [] }
  -- each fighter schedules its upkeep, then its clocks' first decisions
  let s := (List.range fs.length).foldl (fun (s : FS) a =>
    let s := s.schedule fp.upkeep 2 (source s a 0) (.upkeep a)
    match s.fx? a with
    | some x =>
      (List.range x.clocks.length).foldl (fun (s : FS) c =>
        s.schedule fp.opening 6 (source s a c) (.ready a c 0)) s
    | none => s) s
  let s := (List.range script.length).foldl (fun (s : FS) i =>
    match script[i]? with
    | some st => s.schedule st.tick 0 0 (.script i)
    | none => s) s
  -- decisive fighters enter their first phase
  let s := (List.range fs.length).foldl (fun (s : FS) a =>
    match s.fx? a with
    | some x => if fp.decisive.contains (s.actorId a) && 0 < x.vitalityStart && s.life a != .dead
        then s.recordPhase fp a 0 else s
    | none => s) s
  let s := s.fSettle fp
  let s := s.checkEnd fp
  return { s with evs := [] }

/-- Why `ability` cannot begin on `clock` now, if it cannot. -/
def FS.unusable (fp : FightPack) (s : FS) (a c ins : Nat) : Option String :=
  match s.fx? a, s.fs[a]? with
  | some x, some f =>
    match x.known[ins]?, x.clocks[c]? with
    | some kn, some k =>
      match fp.ability? kn.ability with
      | none => some "unknown-ability"
      | some ab =>
        if kn.clock.any (· ≠ c) then some "wrong-clock"
        else if kn.clock.isNone && k.part.isSome && c != 0 && kn.ability != fp.wait then
          some "wrong-clock"
        else if s.now < kn.readyAt then some "cooldown"
        else if 0 < ab.charges && ab.charges ≤ kn.uses then some "spent"
        else if kn.via.any fun v => !((f.gear[v]?).any (·.usable)) then some "no-weapon"
        else none
    | _, _ => some "unknown-instance"
  | _, _ => some "unknown-instance"

/-- The part reason the actor's view gives for a part of `target`. -/
def FS.sensedPart (fp : FightPack) (s : FS) (target : Nat) (ab : AbilityDef) (p : Nat) :
    Option String :=
  match fp.pk.body.part? p, s.fs[target]? with
  | some d, some f =>
    if f.cond p = .gone then some "part-lost"
    else if ab.restricted.any fun t => !(d.tags.contains t) then some "bad-aim"
    else none
  | _, _ => some "part-absent"

/-- Whether `target` is among the choices offered for `ability` to `actor`. -/
def FS.targetable (fp : FightPack) (s : FS) (a : Nat) (ab : AbilityDef) (t : Nat) : Bool :=
  s.present t &&
  (if t = a then ab.target = .ally else
    (match ab.target with
      | .enemy => s.sideOf t != s.sideOf a
      | .ally => s.sideOf t = s.sideOf a
      | .own => false)) &&
  decide (bandDist (s.band a) (s.band t) ≤ ab.reach) &&
  (ab.restricted.isNone ||
    (List.range fp.pk.body.size).any fun p => (s.sensedPart fp t ab p).isNone)

structure Submit where
  actor : Nat
  instance_ : Nat
  generation : Nat
  ability : Nat
  target : Int
  part : Int
  aim : Int
  deriving DecidableEq, Repr

/-- The engine's `submit`: validation against the offered choices, then the start of the
action. A refusal names the reason. -/
def FS.submit (fp : FightPack) (s : FS) (i : Submit) : Except String FS := do
  if s.over then throw "battle-ended"
  let some (a, c) := s.pending | throw "not-your-turn"
  if s.actorId a != i.actor then throw "not-your-turn"
  let some x := s.fx? a | throw "unknown-instance"
  let some kn := x.known[i.instance_]? | throw "unknown-instance"
  -- who a blind or deaf fighter can choose is the perception tranche's: not stated here
  if !((s.fs[a]?).any fun f => f.visual fp.pk) then throw "!blind-viewer"
  if i.generation != 0 then throw "stale-source"
  if kn.ability != i.ability then throw "unknown-ability"
  let some ab := fp.ability? i.ability | throw "unknown-ability"
  -- the target the intent names, if it names one this ability can have
  let spec : Option (Option Nat) :=
    match ab.target with
    | .own => if i.target < 0 && i.part < 0 then some none else none
    | _ => if i.target < 0 then none
           else (s.indexOfId i.target.toNat).map some
  let usable := s.unusable fp a c i.instance_
  let viaOk := !(kn.via.any fun v => !(s.gearUsable a v))
  let clockOk := !(kn.clock.any (· ≠ c))
  let listed : Bool :=
    match spec with
    | some none => usable.isNone && viaOk && clockOk
    | some (some t) => usable.isNone && viaOk && clockOk && s.targetable fp a ab t
    | none => false
  if !listed then
    match usable with
    | some r => throw r
    | none =>
      match spec with
      | some none => throw "compelled"
      | _ => throw "bad-target"
  let target : Option Nat := spec.bind id
  if 0 ≤ i.part then
    match target with
    | none => throw "bad-aim"
    | some t =>
      if !ab.aimable && ab.restricted.isNone then throw "bad-aim"
      match s.sensedPart fp t ab i.part.toNat with
      | some r => throw r
      | none => pure ()
  let aim : Option Nat := if 0 ≤ i.aim then some i.aim.toNat else none
  if let some tag := aim then
    match target with
    | none => throw "bad-aim"
    | some t =>
      if (0 ≤ i.part) && !((fp.pk.body.part? i.part.toNat).any fun d => d.tags.contains tag) then
        throw "bad-aim"
      if (!ab.aimable && ab.restricted.isNone) ||
          !((List.range fp.pk.body.size).any fun p =>
            ((fp.pk.body.part? p).any fun d => d.tags.contains tag) &&
              (s.sensedPart fp t ab p).isNone) then
        throw "bad-aim"
  let partSpec : Option Nat := if 0 ≤ i.part then some i.part.toNat else none
  let s := { s with pending := none }
  return s.begin fp a c i.instance_ target partSpec aim

end Aincrad.Battle
