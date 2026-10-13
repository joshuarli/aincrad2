import Aincrad.Battle.FightStep

/-!
Settling, striking, delivering, the life of an action from its start to its recovery,
released work, the end of the fight and the pump.
-/

namespace Aincrad.Battle

def FS.fSettle (fp : FightPack) (s : FS) : FS :=
  (List.range (s.fs.length + 1)).foldl (fun s _ => s.settlePass fp) s

/-- A part changes condition through the fight: the anatomy step, then the loss of any
source it carried, and the credit of whoever did it. -/
def FS.fSetCondition (fp : FightPack) (s : FS) (a : Nat) (by_ : Option Nat) (part : Nat)
    (to : Cond) : FS :=
  match s.fs[a]? with
  | none => s
  | some f =>
    if !((f.cond part).rank < to.rank) then s
    else
      let (g, es) := setCondition fp.pk f part to
      let s := (s.setFighter a g).emitAll (liftAll es)
      let s := s.modFX a fun x =>
        { x with partBy := (x.partBy.filter (·.1 ≠ part)) ++ (match by_ with
                  | some b => [(part, b)] | none => []),
                 lastAttacker := if to = .gone then by_.filter (· ≠ a) else x.lastAttacker }
      s.cancelLostSources fp a

/-- Damage that got past every defense lands on `part`; the credit of what it did. Returns
the vitality lost. Several equally valid wound kinds are drawn by a keyed stream. -/
def FS.fWound (fp : FightPack) (s : FS) (by_ : Option Nat) (target part : Nat) (delivered : Int)
    (channel : Nat) : Except String (FS × Int) := do
  let pk := fp.pk
  let some f := s.fs[target]? | return (s, 0)
  if delivered ≤ 0 then return (s, 0)
  let some pd := pk.body.part? part | return (s, 0)
  let some (chName, chSever) := pk.channels[channel]? | return (s, 0)
  let made := (f.part part).prosthetic
  let vshare : Int := if made.isSome then 0 else pd.vitalShare
  let loss := pm delivered vshare
  let s := s.emit (.damageBy f.id (by_.map (s.actorId ·) |>.map (fun (n : Nat) => (n : Int)) |>.getD (-1))
    delivered channel part loss)
  let vit := max 0 (min pk.vitalityMax (f.vitality - loss))
  let lost := f.vitality - vit
  let f := { f with vitality := vit }
  let baseInt := max 1 (pm pd.integrity pk.bulk)
  let integrity :=
    match made with
    | some x => max 1 (pm baseInt (((pk.prosthetics[x]?).map fun (q : ProstDef) => q.integrity).getD 1000))
    | none => baseInt
  let f := if (f.part part).injury.isNone then
      let (id, f') := allocateInjury f
      modPart f' part fun p => { p with injury := some id }
    else f
  let f := modPart f part fun p => { p with damage := p.damage + delivered }
  let depth := share delivered integrity
  let cands := candidates pk pd made.isSome channel depth
  let (f, s, cripples, destroys) ←
    match cands with
    | [] => pure (f, s, false, false)
    | [w] =>
      match pk.wounds[w]? with
      | none => pure (f, s, false, false)
      | some d =>
        let (id, f') := allocateInjury f
        let f' := { f' with wounds := f'.wounds ++ [{ id, part, wound := w, severity := d.severity,
                                                         care := 0, treated := false, bled := 0 }] }
        let s := s.emit (.anat (.woundCreated f.id part w d.severity))
        let s := match by_ with
          | some b => s.modFX target fun x => { x with woundBy := x.woundBy ++ [(id, b)] }
          | none => s
        pure (f', s, d.cripples, d.destroys)
    | _ => throw "wound-variant-draw"
  let portion := share (f.part part).damage integrity
  let severAt : Int := if made.isSome then 1000 else chSever
  let detach := decide (severAt ≤ portion) &&
    (made.isSome || (pd.severable && chName == "slash" && decide (pk.body.woundedAt ≤ depth)))
  let f := if detach then modPart f part fun p => { p with detached := true } else f
  let to : Cond :=
    if destroys || severAt ≤ portion then .gone
    else if pk.body.crippledAt ≤ portion || cripples then .crippled
    else if pk.body.woundedAt ≤ portion then .wounded
    else .sound
  let s := s.setFighter target f
  let s := if (f.cond part).rank < to.rank then s.fSetCondition fp target by_ part to else s
  -- credit: whoever struck, unless it struck itself
  let credited := by_.filter (· ≠ target)
  let s := s.modFX target fun x => { x with lastAttacker := credited }
  let s := match credited with
    | some b =>
      let s := s.modFX b fun bx => { bx with dealt := bx.dealt + lost }
      s.modFX target fun x => { x with attackers := FS.addAttacker x.attackers b }
    | none => s
  return (s.fSettle fp, lost)

/-- Damage to the body interrupts the target's actions still in startup. -/
def FS.interruptByDamage (fp : FightPack) (s : FS) (a : Nat) (by_ : Option Nat) : FS :=
  match s.fx? a with
  | none => s
  | some x =>
    (List.range x.clocks.length).foldl (fun s c =>
      match (s.fx? a).bind (·.clock? c) with
      | some k =>
        match k.action with
        | some act =>
          match fp.ability? act.ability with
          | some ab =>
            if k.phase = .startup && s.now < act.resolveAt && ab.byDamage then
              let s := s.emit (.interrupted (s.actorId a) act.ability 0
                (match by_ with | some b => (s.actorId b : Int) | none => -1))
              s.resetClock fp a c (s.now + max ab.recovery fp.floor)
            else s
          | none => s
        | none => s
      | none => s) s

/-- One damaging effect from `attacker` at `target`: interception, location, the wound. -/
def FS.strike (fp : FightPack) (s : FS) (attacker target : Nat) (ctxPart : Option Nat)
    (ab : Option AbilityDef) (channel power : Nat) : FOut := do
  let prot := interceptor s attacker target
  let s := match prot with
    | some p => s.emit (.intercepted (s.actorId p) (s.actorId target) (s.actorId attacker))
    | none => s
  let tgt := prot.getD target
  let loc ← locate fp s tgt (if prot.isSome then none else ab) (if prot.isSome then none else ctxPart)
  match loc with
  | none => return s.emit (.attack (s.actorId attacker) (s.actorId tgt) (-1) false)
  | some p =>
    let s := s.emit (.attack (s.actorId attacker) (s.actorId tgt) p true)
    let s := if s.sideOf tgt = s.sideOf attacker && tgt != attacker then
      { s with friendly := s.friendly + 1 } else s
    let (s, lost) ← s.fWound fp (some attacker) tgt p power channel
    if 0 < lost then return s.interruptByDamage fp tgt (some attacker) else return s

/-! ### Targets and delivery -/

def FS.expand (fp : FightPack) (s : FS) (a : Nat) (ab : AbilityDef) (primary : Option Nat) :
    List Nat :=
  let n := s.fs.length
  let present (i : Nat) := s.present i
  let origin := s.band a
  let withinReach (i : Nat) := bandDist origin (s.band i) ≤ ab.reach
  match ab.target, ab.shape with
  | .own, sh => if sh = .allies || sh = .enemies then
        (List.range n).filter fun i => present i && withinReach i &&
          (if sh = .allies then s.sideOf i = s.sideOf a else s.sideOf i != s.sideOf a)
      else [a]
  | _, .allies => (List.range n).filter fun i => present i && s.sideOf i = s.sideOf a && withinReach i
  | _, .enemies => (List.range n).filter fun i => present i && s.sideOf i != s.sideOf a && withinReach i
  | _, sh =>
    match primary.filter fun t => present t && withinReach t with
    | none => []
    | some first =>
      let slotOf (i : Nat) := ((s.fx? i).map (·.slot)).getD 0
      match sh with
      | .row slot =>
        if slotOf first != slot then []
        else first :: (List.range n).filter fun i =>
          i != first && i != a && present i && withinReach i &&
            s.sideOf i = s.sideOf first && slotOf i = slot
      | .lane =>
        first :: (List.range n).filter fun i =>
          i != first && i != a && present i && withinReach i && s.band i = s.band first
      | _ => [first]

/-- Delivers an action's effects to its targets (`deliver_action`). -/
def FS.deliver (fp : FightPack) (s : FS) (a : Nat) (act : Action) : FOut := do
  let some ab := fp.ability? act.ability | return s
  let s := s.emit (.resolved (s.actorId a) act.ability)
  let targets := s.expand fp a ab act.target
  let mut s := s
  for t in targets do
    if s.over then break
    let part := if act.target = some t then act.part else none
    for e in ab.effects do
      if s.over then break
      match e with
      | .strike ch pw =>
        if s.present t then s ← s.strike fp a t part (some ab) ch pw
      | .protect ticks =>
        if t != a && s.present t then
          s := s.modFX a fun x => { x with protecting := some (t, s.now + ticks) }
  return s.fSettle fp

/-- Starts an action: pays nothing, picks the part a restricted ability aims at, and
schedules the resolve. -/
def FS.begin (fp : FightPack) (s : FS) (a c ins : Nat) (target : Option Nat) (partSpec : Option Nat)
    (aim : Option Nat) : FS :=
  match s.fx? a, s.fs[a]? with
  | some x, some f =>
    match x.known[ins]?, x.clocks[c]? with
    | some kn, some k =>
      match fp.ability? kn.ability with
      | none => s
      | some ab =>
        let startup := ab.startup
        let sourcePart := (kn.via.bind fun v => (f.gear[v]?).bind (·.part)).orElse fun _ => k.part
        let selected : Option Nat :=
          match partSpec with
          | some p => some p
          | none => target.bind fun t => selectPart fp s t ab aim
        let act : Action := { instance_ := ins, ability := kn.ability, via := kn.via, target,
                              aim, part := selected, started := s.now, resolveAt := s.now + startup,
                              released := false, sourcePart }
        let kn' : Known := { kn with readyAt := s.now + ab.cooldown, uses := kn.uses + 1 }
        let s := s.modFX a fun x => { x with known := setAt x.known ins kn' }
        let s := s.emit (.started f.id kn.ability c (match target with | some t => (s.actorId t : Int) | none => -1)
          (match aim with | some t => (t : Int) | none => -1))
        let s := s.modClock a c fun k => { k with phase := .startup, action := some act }
        s.schedule (s.now + startup) 4 (source s a c) (.resolve a c k.generation)
    | _, _ => s
  | _, _ => s

end Aincrad.Battle
