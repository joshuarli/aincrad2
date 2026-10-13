import Aincrad.Battle.FightRun

/-!
The pump: the life of an action from resolve to recovery, released work, upkeep,
scripted interventions, the end of the fight and the entry of the fighters.
-/

namespace Aincrad.Battle

inductive FKind where
  | anat (e : Eff)
  | doctrine (d : Nat)
  | remove
  deriving DecidableEq, Repr

structure FStep where
  actor : Nat
  tick : Nat
  kind : FKind
  deriving DecidableEq, Repr

def FS.activeWork (s : FS) : List Nat :=
  (List.range s.work.length).filter fun i => (s.work[i]?.bind id).isSome

def FS.retire (s : FS) (i : Nat) : FS := { s with work := setAt s.work i none }

def FS.gearUsable (s : FS) (a v : Nat) : Bool := ((s.fs[a]?).bind fun f => f.gear[v]?).any (·.usable)

def FS.workValid (fp : FightPack) (s : FS) (w : Work) : Bool :=
  s.life w.actor = .active &&
  match (s.fx? w.actor).bind (·.clock? w.clock), s.fs[w.actor]? with
  | some k, some f =>
    k.generation = w.sourceGeneration &&
      w.action.via.all fun v =>
        match f.gear[v]? with
        | some g => g.usable && (g.part.orElse fun _ => k.part) = w.action.sourcePart
        | none => false
  | _, _ => false

/-- One released piece of work, checked after an occurrence: sustained work whose source
is no longer valid is retired; nothing else is. -/
def FS.invalidStep (fp : FightPack) (s : FS) (i : Nat) : FS :=
  match s.work[i]?.bind id with
  | some w =>
    match (fp.ability? w.action.ability).map fun (d : AbilityDef) => d.delivery with
    | some (Delivery.sustained _) => if s.workValid fp w then s else s.retire i
    | _ => s
  | none => s

def FS.cancelInvalidWork (fp : FightPack) (s : FS) : FS := s.activeWork.foldl (FS.invalidStep fp) s

/-- The actions due now are released together, before any of them resolves. -/
def FS.releaseDue (fp : FightPack) (s : FS) : FS :=
  (List.range s.fs.length).foldl (fun s a =>
    match s.fx? a with
    | none => s
    | some x =>
      (List.range x.clocks.length).foldl (fun s c =>
        match (s.fx? a).bind (·.clock? c), s.fs[a]? with
        | some k, some f =>
          match k.action with
          | some act =>
            match fp.ability? act.ability with
            | none => s
            | some ab =>
              let tgtOk := act.target.all fun t => s.present t
              let viaOk := act.via.all fun v => s.gearUsable a v
              let partOk := k.part.all fun p => (f.eff fp.pk p).rank < 2
              let selOk := act.part.all fun p =>
                match act.target with
                | some t => (partReason fp s t ab p).isNone
                | none => false
              if k.phase = .startup && act.resolveAt = s.now && !act.released && tgtOk && viaOk &&
                  partOk && selOk && f.life = .active then
                s.modClock a c fun k => { k with action := some { act with released := true } }
              else s
          | none => s
        | _, _ => s) s) s

def FS.recover (fp : FightPack) (s : FS) (a c : Nat) : FS :=
  match (s.fx? a).bind (·.clock? c) with
  | some k =>
    match k.action.bind (fun act => fp.ability? act.ability) with
    | some ab =>
      let at_ := s.now + max ab.recovery fp.floor
      let s := s.modClock a c fun k => { k with phase := .recovery, readyAt := at_ }
      s.schedule at_ 6 (source s a c) (.ready a c k.generation)
    | none => s
  | none => s

def FS.resolveAction (fp : FightPack) (s : FS) (a c gen : Nat) : FOut := do
  let some k := (s.fx? a).bind (·.clock? c) | return s
  if k.generation != gen then return s
  let some act := k.action | return s
  let some ab := fp.ability? act.ability | return s
  let some f := s.fs[a]? | return s
  let invalidSource := (act.via.any fun v => !s.gearUsable a v) ||
    (k.part.any fun p => 2 ≤ (f.eff fp.pk p).rank)
  let invalidTarget := (act.target.any fun t => !s.present t) ||
    (act.part.any fun p =>
      match act.target with
      | some t => (partReason fp s t ab p).isSome
      | none => true)
  if !act.released && (invalidSource || invalidTarget) then
    return s.cancelAction fp a c (if invalidSource then 1 else 2)
  let s ← match ab.delivery with
    | .contact => s.deliver fp a act
    | .projectile travel =>
      let idx := s.work.length
      let w : Work := { actor := a, clock := c, action := act, until_ := s.now + travel,
                        sourceGeneration := gen }
      let s := { s with work := s.work ++ [some w] }
      let s := s.emit (.launched f.id act.ability (s.now + travel))
      pure (s.schedule (s.now + travel) 4 (source s a c) (.work idx))
    | .sustained interval =>
      let idx := s.work.length
      let w : Work := { actor := a, clock := c, action := act, until_ := s.now + ab.active,
                        sourceGeneration := gen }
      let s := { s with work := s.work ++ [some w] }
      let s ← s.deliver fp a act
      pure (if s.over then s else
        s.schedule (s.now + min interval ab.active) 4 (source s a c) (.work idx))
  if s.over then return s
  match (s.fx? a).bind (·.clock? c) with
  | some k' =>
    if k'.generation != gen then return s
    if 0 < ab.active then
      let s := s.modClock a c fun k => { k with phase := .active }
      return s.schedule (s.now + ab.active) 5 (source s a c) (.finish a c gen)
    else return s.recover fp a c
  | none => return s

def FS.resolveWork (fp : FightPack) (s : FS) (i : Nat) : FOut := do
  let some w := s.work[i]?.bind id | return s
  match (fp.ability? w.action.ability).map fun (d : AbilityDef) => d.delivery with
  | some (Delivery.projectile _) =>
    let s ← s.deliver fp w.actor w.action
    return s.retire i
  | some (Delivery.sustained interval) =>
    if w.until_ ≤ s.now || !s.workValid fp w then return s.retire i
    let s ← s.deliver fp w.actor w.action
    if s.over then return s
    return s.schedule (s.now + min interval (w.until_ - s.now)) 4 (source s w.actor w.clock) (.work i)
  | _ => return s

def FS.ready (fp : FightPack) (s : FS) (a c gen : Nat) : FS :=
  match (s.fx? a).bind (·.clock? c), s.fs[a]? with
  | some k, some f =>
    if k.generation != gen || f.life != .active then s
    else if k.part.any fun p => 2 ≤ (f.eff fp.pk p).rank then s
    else
      let s := s.modClock a c fun k => { k with phase := .idle, action := none }
      { s with pending := some (a, c) }
  | _, _ => s

/-! ### Upkeep: the bleed, credited -/

def FS.upkeep (fp : FightPack) (s : FS) (a : Nat) : FS :=
  match s.fs[a]?, s.fx? a, fp.pk.bloodMax with
  | some f, some x, some bmax =>
    if !f.life.present then s
    else
      let pk := fp.pk
      let wb := woundBleed pk f
      let sb := stumpBleed pk f
      let bleed := wb + sb
      -- the credited source: the largest open bleed, ties to the lowest identity
      let cand : List (Int × Nat × Option Nat) := f.wounds.filterMap fun w =>
        match pk.wounds[w.wound]? with
        | some d =>
          if liveWound pk f w && !bleedingControlled pk w d && 0 < d.bleed &&
              (d.clots = 0 || w.bled < d.clots) then
            some (d.bleed, w.id, (x.woundBy.find? (·.1 = w.id)).map (·.2))
          else none
        | none => none
      let best := cand.foldl (fun (b : Option (Int × Nat × Option Nat)) c =>
        match b with
        | none => some c
        | some b => if c.1 > b.1 || (c.1 = b.1 && c.2.1 < b.2.1) then some c else some b) none
      let stumps := (List.range pk.body.size).filter (openStump pk f)
      let (most, credited) : Int × Option Nat :=
        stumps.foldl (fun (acc : Int × Option Nat) p =>
          let (m, cr) := acc
          let id := (f.part p).injury
          let win := (best.map (·.2.1))
          if pk.body.stumpBleed > m || (pk.body.stumpBleed = m &&
              id.any fun i => win.all fun w => i < w) then
            (pk.body.stumpBleed, (x.partBy.find? (·.1 = p)).map (·.2))
          else acc) (match best with | some b => (b.1, b.2.2) | none => (0, none))
      let wounds' := f.wounds.map fun w =>
        if liveWound pk f w then { w with bled := min 65535 (w.bled + 1) } else w
      let blood := f.blood.getD 0
      let blood' := if 0 < bleed then max 0 (min bmax (blood - bleed)) else blood
      let f' := { f with wounds := wounds', blood := some blood' }
      let s := s.setFighter a f'
      let s := if 0 < bleed then
          let s := if 0 < most then s.modFX a fun x => { x with lastAttacker := credited } else s
          s.fSettle fp
        else s
      -- the next upkeep, while the fighter is still in the fight
      if s.life a |>.present then
        s.schedule (s.now + fp.upkeep) 2 (source s a 0) (.upkeep a)
      else s
  | _, _, _ => s

/-! ### Phases and scripted interventions -/

def FS.recordPhase (fp : FightPack) (s : FS) (a doctrine : Nat) : FS :=
  let id := s.actorId a
  if s.phases.any fun (i, d, _) => i = id && d = doctrine then s
  else
    let observers := (List.range s.fs.length).filter (fun j =>
      s.life j = .active && ((s.fs[j]?).any fun f => f.visual fp.pk)) |>.map s.actorId
    let s := s.emit (.phase id doctrine)
    { s with phases := s.phases ++ [(id, doctrine, observers)] }

def FS.scripted (fp : FightPack) (s : FS) (st : FStep) : FOut := do
  let pk := fp.pk
  let a := (s.indexOfId st.actor).getD s.fs.length
  match s.fs[a]? with
  | none => return s
  | some f =>
    let s ← match st.kind with
      | .remove =>
        if f.life.present then
          pure ((s.modFX a fun x => { x with lastAttacker := none }).fDie fp a)
        else pure s
      | .doctrine d =>
        if f.life = .active && 0 < f.vitality then pure (s.recordPhase fp a d) else pure s
      | .anat e =>
        match e with
        | .strike ch pw => s.strike fp a a none none ch pw
        | _ =>
          -- the anatomy effects: the same rules, run on the anatomy slice
          let r : Run := { w := { fighters := s.fs, horizon := 0 }, evs := [] }
          let r := match e with
            | .wound tag w => effWound pk r a tag w
            | .sever tag => effSever pk r a tag
            | .draw eq => effDraw pk r a eq
            | .rearm => effRearm pk r a
            | .treat c => effTreat pk r a c
            | .strike _ _ => r
          let s := { s with fs := r.w.fighters }
          let s := s.emitAll (liftAll r.evs)
          -- a part lost or crippled by the effect takes its sources with it
          pure (s.cancelLostSources fp a)
    return s.fSettle fp

/-! ### The end of the fight -/

def FS.canStillAct (fp : FightPack) (s : FS) (a : Nat) : Bool :=
  match s.fs[a]?, s.fx? a with
  | some f, some x =>
    f.life = .active && x.clocks.any fun k => k.part.all fun p => (f.eff fp.pk p).rank < 2
  | _, _ => false

def FS.standingSides (fp : FightPack) (s : FS) : List Nat :=
  (List.range s.fs.length).foldl (fun acc a =>
    if s.canStillAct fp a && !acc.contains (s.sideOf a) then acc ++ [s.sideOf a] else acc) []

def FS.finish (fp : FightPack) (s : FS) (winnerSide : Option Nat) : FS :=
  let sides := (s.fs.map (·.side)).eraseDups.mergeSort fun x y => decide (x ≤ y)
  let s := sides.foldl (fun s side =>
    let members := (List.range s.fs.length).filter fun a => s.sideOf a = side
    let result :=
      if winnerSide = some side then 0
      else 1
    let _ := members
    s.emit (.sideResolved side result)) s
  let s := s.emit .ended
  { s with work := s.work.map fun _ => none, queue := [], over := true, pending := none }

/-- The fight ends once at most one side can still act; whoever holds the field decides
what happens to the downed. -/
def FS.checkEnd (fp : FightPack) (s : FS) : FS :=
  if s.over then s
  else if s.activeWork.any (fun i =>
      match (s.work[i]?.bind id).bind (fun w => (fp.ability? w.action.ability).map fun (d : AbilityDef) => d.delivery) with
      | some (Delivery.projectile _) => true
      | _ => false) then s
  else if s.queue.any (fun o => o.tick = s.now && o.phase = 4) then s
  else
    let standing := s.standingSides fp
    if 1 < standing.length then s
    else
      let winner := match standing with | [one] => some one | _ => none
      let victor := (List.range s.fs.length).find? fun a => s.canStillAct fp a && some (s.sideOf a) = winner
      let s := match winner with
        | some side =>
          (List.range s.fs.length).foldl (fun (s : FS) (a : Nat) =>
            if s.life a = Life.downed && s.sideOf a != side then
              (s.modFX a fun x => { x with lastAttacker := victor }).fDie fp a
            else s) s
        | none => s
      s.finish fp winner

/-! ### The pump -/

def FS.process (fp : FightPack) (script : List FStep) (s : FS) (o : Occ) : FOut := do
  let s := { s with now := o.tick }
  let s := if o.phase = 4 then s.releaseDue fp else s
  let s ← match o.what with
    | .script i =>
      match script[i]? with
      | some st => s.scripted fp st
      | none => pure s
    | .upkeep a => pure (s.upkeep fp a)
    | .resolve a c g => s.resolveAction fp a c g
    | .finish a c g =>
      pure (match (s.fx? a).bind (·.clock? c) with
        | some k => if k.generation = g then s.recover fp a c else s
        | none => s)
    | .ready a c g => pure (s.ready fp a c g)
    | .work i => s.resolveWork fp i
  return (s.cancelInvalidWork fp).checkEnd fp

/-- Runs occurrences through `horizon` until a decision is pending or the fight is over. -/
def FS.pump (fp : FightPack) (script : List FStep) (horizon : Nat) : Nat → FS → FOut
  | 0, _ => throw "pump-budget"
  | fuel + 1, s => do
    if s.over || s.pending.isSome then return s
    match popMin s.queue with
    | none => throw "stall"
    | some (o, rest) =>
      if horizon < o.tick then return s
      let s := { s with queue := rest }
      let s ← s.process fp script o
      s.pump fp script horizon fuel

end Aincrad.Battle
