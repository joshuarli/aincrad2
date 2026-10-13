import Aincrad.Battle.Fight

/-!
The transitions of the timeline: beginning, resolving and recovering actions, striking
with interception and location, source loss, released work, what a death sets off, the
end of the fight, and the pump that orders occurrences.
-/

namespace Aincrad.Battle

def liftAll (es : List Ev) : List FEv := es.map FEv.anat

/-- Absolute value difference of two bands. -/
def bandDist (a b : Nat) : Nat := if a ≤ b then b - a else a - b

def FS.band (s : FS) (a : Nat) : Nat := ((s.fx? a).map (·.band)).getD 0

/-- Position of `x` in the list, as an option. -/
def cancelCodes : Nat × Nat × Nat := (0, 1, 2)

def FS.emitAll (s : FS) (es : List FEv) : FS := { s with evs := s.evs ++ es }

/-! ### Clocks -/

def FS.resetClock (fp : FightPack) (s : FS) (a c at_ : Nat) : FS :=
  match (s.fx? a).bind (·.clock? c) with
  | none => s
  | some k =>
    let gen := k.generation + 1
    let s := s.modClock a c fun k => { k with generation := gen, phase := .recovery,
                                              action := none, readyAt := at_ }
    s.schedule at_ 6 (source s a c) (.ready a c gen)

/-- The engine's `cancel_action` for a lost source or target: the action is interrupted,
the clock decides again after the recovery floor. -/
def FS.cancelAction (fp : FightPack) (s : FS) (a c reason : Nat) : FS :=
  match (s.fx? a).bind (·.clock? c) with
  | none => s
  | some k =>
    match k.action with
    | none => s
    | some act =>
      let s := s.emit (.interrupted (s.actorId a) act.ability reason (-1))
      s.resetClock fp a c (s.now + fp.floor)

def FS.effOf (fp : FightPack) (s : FS) (a part : Nat) : Cond :=
  match s.fs[a]? with
  | some f => f.eff fp.pk part
  | none => .gone

/-- One clock after a part changed: a startup action not yet released whose piece can no
longer be used, or whose anchor part is lost or crippled, is cancelled. -/
def FS.lostStep (fp : FightPack) (a : Nat) (s : FS) (c : Nat) : FS :=
  match (s.fx? a).bind (·.clock? c), s.fs[a]? with
  | some k, some f =>
    match k.action with
    | some act =>
      if k.phase = .startup && !act.released &&
          ((act.via.any fun v => (f.gear[v]?).any fun g => !g.usable) ||
           (k.part.any fun p => 2 ≤ (f.eff fp.pk p).rank)) then
        s.cancelAction fp a c 1
      else s
    | none => s
  | _, _ => s

def FS.cancelLostSources (fp : FightPack) (s : FS) (a : Nat) : FS :=
  match s.fx? a with
  | none => s
  | some x => (List.range x.clocks.length).foldl (FS.lostStep fp a) s

/-- The engine's `remove_from_fight`: startup actions are cancelled and every clock is
bumped, except an action released this very tick, which still lands. -/
def FS.removeFromFight (fp : FightPack) (s : FS) (a : Nat) : FS :=
  match s.fx? a with
  | none => s
  | some x =>
    let s := (List.range x.clocks.length).foldl (fun s c =>
      match (s.fx? a).bind (·.clock? c) with
      | some k =>
        match k.action with
        | some act => if k.phase = .startup && !act.released then s.cancelAction fp a c 1 else s
        | none => s
      | none => s) s
    let s := (List.range x.clocks.length).foldl (fun s c =>
      match (s.fx? a).bind (·.clock? c) with
      | some k =>
        let keep := k.action.any fun act => act.released && act.resolveAt = s.now
        if keep then s
        else s.modClock a c fun k => { k with generation := k.generation + 1, action := none,
                                              phase := .idle }
      | none => s) s
    { s with pending := match s.pending with
      | some (p, _) => if p = a then none else s.pending
      | none => none }

/-! ### The tide -/

def clampI (lo hi v : Int) : Int := max lo (min hi v)

def FS.moveTide (fp : FightPack) (s : FS) (shift : Int) : FS :=
  if shift = 0 then s
  else
    let to := clampI (-fp.tideBound) fp.tideBound (s.tide + shift)
    if to = s.tide then s else (s.emit (.tide s.tide to)) |> fun t => { t with tide := to }

/-- The surviving side's tide after a decisive fall: `max(relative + step, surging)`
bounded above, signed by the fallen side's place (the first side is against the tide, the
second for it, any other side neither). -/
def tideSign (sideIndex : Nat) : Int := match sideIndex with | 0 => -1 | 1 => 1 | _ => 0

/-- The change a decisive fall makes to the tide, seen from the surviving side. -/
def tideShift (step surging bound relative sign : Int) : Int :=
  (min (max (relative + step) surging) bound - relative) * sign

def FS.decisiveFall (fp : FightPack) (s : FS) (a : Nat) : FS :=
  let sign := tideSign (s.sideIndex (s.sideOf a))
  if sign = 0 then s
  else s.moveTide fp (tideShift fp.tideStep fp.tideSurging fp.tideBound (s.tide * sign) sign)

/-! ### Death and what follows -/

def Option.toInt (o : Option Nat) : Int := match o with | some n => n | none => -1

def FS.byOf (s : FS) (a : Nat) : Int :=
  match (s.fx? a).bind (·.lastAttacker) with
  | some k => s.actorId k
  | none => -1

/-- Replaces the bare `Died`/`Downed` of the anatomy model with their credited forms. -/
def FS.annotate (s : FS) (a : Nat) (es : List Ev) : List FEv :=
  es.map fun e => match e with
    | .died i => if i = s.actorId a then .died i (s.byOf a) else .anat e
    | .downedEv i => if i = s.actorId a then .downedBy i (s.byOf a) else .anat e
    | .damage ac amt ch p v => .anat (.damage ac amt ch p v)
    | e => .anat e

def FS.addAttacker (l : List Nat) (a : Nat) : List Nat :=
  if l.contains a then l else (l ++ [a]).mergeSort fun x y => decide (x ≤ y)

/-- Credit for a fall: only a fighter of another side than the fallen one takes the kill, and
the other attackers on that side take assists. -/
def FS.creditKill (s : FS) (killer fallenSide : Nat) (attackers : List Nat) : FS :=
  if s.sideOf killer != fallenSide then
    let s := s.modFX killer fun kx => { kx with kills := kx.kills + 1, lastHit := true }
    attackers.foldl (fun s h => if h = killer then s else
      s.modFX h fun hx => { hx with assists := hx.assists + 1 }) s
  else s

/-- The engine's `die`, with its consequences: the credited `Died`, the decisive
milestone and tide, removal from the fight and the killer's tally. -/
def FS.fDie (fp : FightPack) (s : FS) (a : Nat) : FS :=
  match s.fs[a]?, s.fx? a with
  | some f, some x =>
    if f.life = .dead then s
    else
      let (g, es) := die fp.pk f
      let s := s.setFighter a g
      let killer := x.lastAttacker
      let s := { s with evs := s.evs ++ s.annotate a es,
                        deaths := s.deaths ++ [(f.id, killer.map fun k => s.actorId k)] }
      let decisive := fp.decisive.contains f.id && decide (0 < x.vitalityStart)
      let s :=
        if decisive then
          let s := s.emit (.bossDefeated f.id (s.byOf a) f.side)
          s.decisiveFall fp a
        else s
      let s := s.removeFromFight fp a
      match killer with
      | some k => s.creditKill k f.side x.attackers
      | none => s
  | _, _ => s

def FS.fDown (fp : FightPack) (s : FS) (a : Nat) : FS :=
  match s.fs[a]? with
  | some f =>
    let (g, es) := down f
    let s := s.setFighter a g
    let s := { s with evs := s.evs ++ s.annotate a es }
    s.removeFromFight fp a
  | none => s

/-- One pass of the settle loop: each fighter in order, with what its fall sets off. -/
def FS.settlePass (fp : FightPack) (s : FS) : FS :=
  (List.range s.fs.length).foldl (fun s a =>
    match s.fs[a]? with
    | none => s
    | some f =>
      if !f.life.present then s
      else
        let (g, es, _) := settleOne fp.pk f
        if f.life != .dead && g.life = .dead then s.fDie fp a
        else if f.life = .active && g.life = .downed then s.fDown fp a
        else ((s.setFighter a g).emitAll (liftAll es))) s

end Aincrad.Battle
