import Aincrad.Battle.Admit

/-!
The timeline of a fight under `reference-v1`: abilities, the action clocks that carry
them, the occurrence queue, targeting, interception, source loss, released work, the
consequences of a death and the end of the fight.

This module sits above the anatomy model: it uses `Aincrad.Battle`'s fighters, `enterFighter`,
`setCondition`, `settleOne`, `refresh` and the scripted effects unchanged, and adds what
the engine does around them. The fight is stated for packs without statuses, nerve,
morale, armor, guards or zones: the parameters cannot name them. Where the engine draws a
keyed random value (the hit location over several candidates, a wound variant among
several) the model says `unsupported`.
-/

namespace Aincrad.Battle

/-! ### Authored abilities -/

inductive Delivery where
  | contact
  | projectile (travel : Nat)
  | sustained (interval : Nat)
  deriving DecidableEq, Repr

inductive TargetKind where
  | enemy | ally | own
  deriving DecidableEq, Repr

inductive Shape where
  | single
  | row (slot : Nat)
  | lane
  | enemies
  | allies
  deriving DecidableEq, Repr

inductive FEffect where
  | strike (channel power : Nat)
  | protect (ticks : Nat)
  deriving DecidableEq, Repr

structure AbilityDef where
  startup : Nat
  active : Nat
  recovery : Nat
  cooldown : Nat
  charges : Nat
  reach : Nat
  delivery : Delivery
  restricted : Option Nat
  aimable : Bool
  target : TargetKind
  shape : Shape
  effects : List FEffect
  byDamage : Bool
  deriving DecidableEq, Repr

structure FightPack where
  pk : Pack
  abilities : List AbilityDef
  /-- Natural equipment definition and the abilities it grants. -/
  grants : List (Nat × List Nat)
  /-- Clock `k` is anchored on part `sources[k]`; empty means one unanchored clock. -/
  sources : List Nat
  wait : Nat
  /-- Actors of the decisive species. -/
  decisive : List Nat
  tideStep : Int
  tideSurging : Int
  tideBound : Int
  upkeep : Nat
  opening : Nat
  floor : Nat
  doctrines : Nat
  deriving DecidableEq, Repr

structure FightInit where
  band : Nat
  slot : Nat
  deriving DecidableEq, Repr

/-! ### State -/

structure Known where
  ability : Nat
  via : Option Nat
  clock : Option Nat
  readyAt : Nat
  uses : Nat
  deriving DecidableEq, Repr

inductive Phase where
  | idle | startup | active | recovery
  deriving DecidableEq, Repr

structure Action where
  instance_ : Nat
  ability : Nat
  via : Option Nat
  target : Option Nat
  aim : Option Nat
  part : Option Nat
  started : Nat
  resolveAt : Nat
  released : Bool
  sourcePart : Option Nat
  deriving DecidableEq, Repr

structure Clock where
  part : Option Nat
  generation : Nat
  phase : Phase
  readyAt : Nat
  action : Option Action
  deriving DecidableEq, Repr

/-- What a fighter has beyond its body: abilities, clocks, place, ward and credit. -/
structure FX where
  known : List Known
  clocks : List Clock
  band : Nat
  slot : Nat
  protecting : Option (Nat × Nat)
  lastAttacker : Option Nat
  attackers : List Nat
  dealt : Int
  kills : Nat
  assists : Nat
  lastHit : Bool
  vitalityStart : Int
  woundBy : List (Nat × Nat)
  partBy : List (Nat × Nat)
  deriving DecidableEq, Repr

structure Work where
  actor : Nat
  clock : Nat
  action : Action
  until_ : Nat
  sourceGeneration : Nat
  deriving DecidableEq, Repr

inductive What where
  | script (i : Nat)
  | upkeep (a : Nat)
  | resolve (a clock gen : Nat)
  | finish (a clock gen : Nat)
  | ready (a clock gen : Nat)
  | work (i : Nat)
  deriving DecidableEq, Repr

structure Occ where
  tick : Nat
  phase : Nat
  source : Nat
  seq : Nat
  what : What
  deriving DecidableEq, Repr

inductive FEv where
  | anat (e : Ev)
  | started (actor ability clock : Nat) (target aim : Int)
  | resolved (actor ability : Nat)
  | attack (attacker target : Nat) (location : Int) (hit : Bool)
  | intercepted (protector warded attacker : Nat)
  | interrupted (actor ability : Nat) (reason : Nat) (by_ : Int)
  | launched (actor ability impact : Nat)
  | died (actor : Nat) (by_ : Int)
  | downedBy (actor : Nat) (by_ : Int)
  | bossDefeated (actor : Nat) (by_ : Int) (side : Nat)
  | tide (from_ to : Int)
  | phase (actor doctrine : Nat)
  | damageBy (actor : Nat) (by_ : Int) (amount : Int) (channel : Nat) (part vitality : Int)
  | sideResolved (side : Nat) (result : Nat)
  | ended
  deriving DecidableEq, Repr

structure FS where
  fs : List Fighter
  xs : List FX
  now : Nat
  seq : Nat
  queue : List Occ
  pending : Option (Nat × Nat)
  work : List (Option Work)
  tide : Int
  over : Bool
  horizon : Int
  deaths : List (Nat × Option Nat)
  friendly : Nat
  phases : List (Nat × Nat × List Nat)
  evs : List FEv
  deriving DecidableEq, Repr

abbrev FOut := Except String FS

/-! ### Reading -/

def FS.emit (s : FS) (e : FEv) : FS := { s with evs := s.evs ++ [e] }

def FS.fighter? (s : FS) (a : Nat) : Option Fighter := s.fs[a]?

def FS.fx? (s : FS) (a : Nat) : Option FX := s.xs[a]?

def FS.setFighter (s : FS) (a : Nat) (f : Fighter) : FS := { s with fs := setAt s.fs a f }

def FS.setFX (s : FS) (a : Nat) (x : FX) : FS := { s with xs := setAt s.xs a x }

def FS.modFX (s : FS) (a : Nat) (g : FX → FX) : FS :=
  match s.xs[a]? with
  | some x => s.setFX a (g x)
  | none => s

def FS.modClock (s : FS) (a c : Nat) (g : Clock → Clock) : FS :=
  s.modFX a fun x => { x with clocks := match x.clocks[c]? with
    | some k => setAt x.clocks c (g k)
    | none => x.clocks }

def FS.life (s : FS) (a : Nat) : Life := (s.fs[a]?).map (·.life) |>.getD .dead

def FS.actorId (s : FS) (a : Nat) : Nat := (s.fs[a]?).map (·.id) |>.getD 0

def FS.indexOfId (s : FS) (id : Nat) : Option Nat :=
  (List.range s.fs.length).find? fun i => s.actorId i = id

def FS.sideOf (s : FS) (a : Nat) : Nat := (s.fs[a]?).map (·.side) |>.getD 0

/-- Position of a side among the distinct sides in ascending order. -/
def FS.sideIndex (s : FS) (side : Nat) : Nat :=
  ((s.fs.map (·.side)).eraseDups.filter (· < side)).length

def FS.present (s : FS) (a : Nat) : Bool := (s.life a).present

def FightPack.ability? (fp : FightPack) (i : Nat) : Option AbilityDef := fp.abilities[i]?

def source (s : FS) (a c : Nat) : Nat := s.actorId a * 256 + c

def phaseRank : String → Nat
  | "script" => 0 | "upkeep" => 2 | "resolve" => 4 | "finish" => 5 | _ => 6

def FS.schedule (s : FS) (tick phase src : Nat) (w : What) : FS :=
  { s with queue := s.queue ++ [{ tick, phase, source := src, seq := s.seq, what := w }],
           seq := s.seq + 1 }

def Occ.lt (a b : Occ) : Bool :=
  a.tick < b.tick || (a.tick = b.tick && (a.phase < b.phase ||
    (a.phase = b.phase && (a.source < b.source || (a.source = b.source && a.seq < b.seq)))))

/-- The earliest occurrence and the rest of the queue. -/
def popMin (q : List Occ) : Option (Occ × List Occ) :=
  match q with
  | [] => none
  | x :: xs =>
    let m := xs.foldl (fun m o => if o.lt m then o else m) x
    some (m, q.erase m)

def peekTick (q : List Occ) : Option Nat := (popMin q).map (·.1.tick)

/-! ### Clocks and abilities -/

def FX.clock? (x : FX) (c : Nat) : Option Clock := x.clocks[c]?

/-- The clock a piece mounted on `part` is bound to: the nearest source on the way up. -/
def boundClock (fp : FightPack) (part : Option Nat) : Option Nat :=
  let b := fp.pk.body
  let rec go : Nat → Option Nat → Option Nat
    | 0, _ => none
    | _, none => none
    | k + 1, some p =>
      match fp.sources.findIdx? (· = p) with
      | some c => if c < fp.sources.length then some c else none
      | none => go k (b.parent p)
  go b.size part

def grantsFor (fp : FightPack) (def_ : Nat) : List Nat :=
  ((fp.grants.find? (·.1 = def_)).map (·.2)).getD []

/-- The abilities a fighter holds, in instance order: carried before natural, then by the
canonical key `(order, ability, via)`; the wait is granted last and unbound. -/
def grantKnown (fp : FightPack) (f : Fighter) : List Known :=
  let idx := List.range f.gear.length
  let nat (i : Nat) : Bool := (f.gear[i]?).any fun g => (fp.pk.equip? g.def_).any (·.natural)
  let order := (idx.filter fun i => !nat i) ++ (idx.filter nat)
  let granted : List (Nat × Option Nat) := order.foldl (fun acc i =>
    match f.gear[i]? with
    | none => acc
    | some g => acc ++ (grantsFor fp g.def_).map fun ab => (ab, some i)) []
  let all := granted ++ [(fp.wait, none)]
  let keyOrder (v : Option Nat) : Nat := match v with
    | none => 2
    | some i => if nat i then 1 else 0
  let withKey := all.map fun (ab, via) => ((keyOrder via, ab, via.getD 0), ab, via)
  let sorted := withKey.mergeSort fun a b =>
    decide (a.1.1 < b.1.1 ∨ (a.1.1 = b.1.1 ∧ (a.1.2.1 < b.1.2.1 ∨
      (a.1.2.1 = b.1.2.1 ∧ a.1.2.2 ≤ b.1.2.2))))
  let dedup := sorted.foldl (fun acc x =>
    match acc.getLast? with
    | some l => if l.2 = x.2 then acc else acc ++ [x]
    | none => [x]) []
  dedup.map fun (_, ab, via) =>
    { ability := ab, via, clock := boundClock fp (via.bind fun i => (f.gear[i]?).bind (·.part)),
      readyAt := 0, uses := 0 }

def initClocks (fp : FightPack) : List Clock :=
  let n := max fp.sources.length 1
  (List.range n).map fun k =>
    { part := fp.sources[k]?, generation := 0, phase := .idle, readyAt := fp.opening, action := none }

/-! ### Part eligibility and location -/

/-- Why `part` of `target` cannot be struck by `ability`, if it cannot. -/
def partReason (fp : FightPack) (s : FS) (target : Nat) (ab : AbilityDef) (part : Nat) :
    Option String :=
  match fp.pk.body.part? part with
  | none => some "part-absent"
  | some d =>
    match s.fs[target]? with
    | none => some "part-absent"
    | some f =>
      if f.cond part = .gone then some "part-lost"
      else if ab.restricted.any fun t => !(d.tags.contains t) then some "bad-aim"
      else none

def eligibleParts (fp : FightPack) (s : FS) (target : Nat) (ab : AbilityDef) : List Nat :=
  (List.range fp.pk.body.size).filter fun p => (partReason fp s target ab p).isNone

/-- The part a restricted ability selects when it starts. -/
def selectPart (fp : FightPack) (s : FS) (target : Nat) (ab : AbilityDef) (aim : Option Nat) :
    Option Nat :=
  ab.restricted.bind fun tag =>
    (eligibleParts fp s target ab).find? fun p =>
      ((fp.pk.body.part? p).any fun d => d.tags.contains tag) &&
      aim.all fun t => (fp.pk.body.part? p).any fun d => d.tags.contains t

/-- A part a blow may land on: still on, and carrying the ability's restricting tag. -/
def locateEligible (fp : FightPack) (s : FS) (target : Nat) (ab : Option AbilityDef) (p : Nat) :
    Bool :=
  match fp.pk.body.part? p, s.fs[target]? with
  | some d, some f =>
    f.cond p != .gone && (match ab with
      | some a => a.restricted.all fun t => d.tags.contains t
      | none => true)
  | _, _ => false

/-- The parts a blow could land on when none is chosen: eligible ones with weight. -/
def locateWeighted (fp : FightPack) (s : FS) (target : Nat) (ab : Option AbilityDef) : List Nat :=
  (List.range fp.pk.body.size).filter fun p =>
    locateEligible fp s target ab p && ((fp.pk.body.part? p).any fun d => decide (0 < d.weight))

/-- Hit location: the chosen part if eligible, nothing if not; with none chosen the one
weighted part still on; several would be drawn by a keyed stream. -/
def locate (fp : FightPack) (s : FS) (target : Nat) (ab : Option AbilityDef) (part : Option Nat) :
    Except String (Option Nat) :=
  match part with
  | some p => .ok (if locateEligible fp s target ab p then some p else none)
  | none =>
    match locateWeighted fp s target ab with
    | [] => .ok none
    | [p] => .ok (some p)
    | _ => .error "hit-location-draw"

/-! ### Interception -/

/-- Who steps in front of a blow aimed at `target`: a ward-keeper of the same side with
the ward still running, in the same band, and able to react. -/
def interceptor (s : FS) (attacker target : Nat) : Option Nat :=
  (List.range s.fs.length).find? fun i =>
    i != target && i != attacker && s.sideOf i = s.sideOf target &&
      ((s.fx? i).bind (·.protecting)).any (fun (ward, until_) => ward = target && s.now < until_) &&
      ((s.fx? i).map (·.band)) = ((s.fx? target).map (·.band)) &&
      s.life i = .active

end Aincrad.Battle
