import Aincrad.Oracle.Registry
import Aincrad.Time.Session

/-!
Unfinished reference model for bounded GameSession ingress. Its world projection is an
immutable parameter; unpaused scheduler, standing-plan, controller and encounter work
is unsupported rather than approximated. This file is outside the accepted Lean library
until its transition definitions elaborate and can be checked against production.
-/

namespace Aincrad.Oracle.Ops.SessionOps

open Aincrad.Time

private def paramsSchema := "session.params/1"
private def stateSchema := "session/1"

private def field (ms : List (String × J)) (k : String) : P J :=
  match ms.find? (·.1 == k) with
  | some (_, v) => pure v
  | none => throw .missingKey

private def obj (j : J) : P (List (String × J)) :=
  match j with
  | .obj ms => pure ms
  | _ => throw .wrongType

private def arr (j : J) : P (List J) :=
  match j with
  | .arr xs => pure xs
  | _ => throw .wrongType

private def nat (j : J) : P Nat :=
  match j with
  | .num d => match d.toNat? with | some n => pure n | none => throw .outOfRange
  | _ => throw .wrongType

private def bool (j : J) : P Bool :=
  match j with
  | .bool b => pure b
  | _ => throw .wrongType

private def jn (n : Nat) : J := .num (toString n)

private structure SessionState where
  players : Nat
  world : J
  minute : Nat := 0
  millis : Nat := 0
  position : Nat := 0
  lastOrder : Nat := 0
  paused : Bool := false
  pending : List PausedInput := []
  log : List PausedInput := []

private def inputJ (i : PausedInput) : J :=
  .obj [("after", jn i.after),
    ("at", .obj [("minute", jn i.minute), ("subminute_millis", jn i.millis)]),
    ("input", .obj [("pause", .obj [("paused", .bool i.paused)])]),
    ("order", jn i.order)]

private def instantOf (j : J) : P (Nat × Nat) := do
  let ms ← obj j
  keysExact ms ["minute", "subminute_millis"]
  return (← nat (← field ms "minute"), ← nat (← field ms "subminute_millis"))

private def inputOf (j : J) : P PausedInput := do
  let ms ← obj j
  keysExact ms ["after", "at", "input", "order"]
  let stamp ← instantOf (← field ms "at")
  let inn ← obj (← field ms "input")
  keysExact inn ["pause"]
  let pause ← obj (← field inn "pause")
  keysExact pause ["paused"]
  let order ← nat (← field ms "order")
  let after ← nat (← field ms "after")
  let paused ← bool (← field pause "paused")
  return { minute := stamp.1, millis := stamp.2, order := order, after := after, paused := paused }

private def timeLe (leftMinute leftMillis rightMinute rightMillis : Nat) : Bool :=
  leftMinute < rightMinute || (leftMinute == rightMinute && leftMillis ≤ rightMillis)

private def before (x y : PausedInput) : Bool :=
  timeLe x.minute x.millis y.minute y.millis &&
    (x.minute != y.minute || x.millis != y.millis || x.order ≤ y.order)

private def insertInput (x : PausedInput) : List PausedInput → List PausedInput
  | [] => [x]
  | y :: ys => if before x y then x :: y :: ys else y :: insertInput x ys

private def encode (s : SessionState) : J :=
  .obj [("controls", .arr ((List.range s.players).map fun _ =>
      .obj [("active", .bool false), ("generation", jn 0), ("plan", .null),
        ("resource_spent", .arr []), ("spent", jn 0)])),
    ("decisions", .arr []), ("encounter_resources", .arr []),
    ("input_log", .arr (s.log.map inputJ)), ("last_order", jn s.lastOrder),
    ("next_opportunity", jn 1),
    ("now", .obj [("minute", jn s.minute), ("subminute_millis", jn s.millis)]),
    ("observed_debits", .arr ((List.range s.players).map fun _ => jn 0)),
    ("paused", .bool s.paused), ("pending_inputs", .arr (s.pending.map inputJ)),
    ("players", jn s.players), ("position", jn s.position), ("schema", .str stateSchema),
    ("slots", .arr []), ("turns", .arr []), ("world", s.world),
    ("world_live_encounters", .bool true)]

private def decode (j : J) : P SessionState := do
  let ms ← obj j
  keysExact ms ["controls", "decisions", "encounter_resources", "input_log", "last_order",
    "next_opportunity", "now", "observed_debits", "paused", "pending_inputs", "players",
    "position", "schema", "slots", "turns", "world", "world_live_encounters"]
  let now ← instantOf (← field ms "now")
  let log ← (arr (← field ms "input_log")).bind (·.mapM inputOf)
  let pending ← (arr (← field ms "pending_inputs")).bind (·.mapM inputOf)
  let players ← nat (← field ms "players")
  let world ← field ms "world"
  let position ← nat (← field ms "position")
  let lastOrder ← nat (← field ms "last_order")
  let paused ← bool (← field ms "paused")
  let state : SessionState := { players := players, world := world, minute := now.1, millis := now.2,
    position := position, lastOrder := lastOrder, paused := paused, pending := pending, log := log }
  if encode state != j then throw .wrongType
  return state

private def unsupportedAnswer (input : J) (feature : String) : Answer :=
  { input, result := .unsupported feature, events := [], random := [], post := .null }

private def applied (input : J) (state : SessionState) (result : J := .obj []) : Answer :=
  { input, result := .applied result, events := [], random := [], post := encode state }

private def submit (s : SessionState) (input : J) : P Answer := do
  let ms ← obj input
  keysExact ms ["after", "at", "order", "paused"]
  let stamp ← instantOf (← field ms "at")
  let after ← nat (← field ms "after")
  let order ← nat (← field ms "order")
  let paused ← bool (← field ms "paused")
  let i : PausedInput := { minute := stamp.1, millis := stamp.2,
    after := after, order := order, paused := paused }
  if i.minute < s.minute ∨ (i.minute == s.minute ∧ i.millis < s.millis) ∨ i.order ≤ s.lastOrder then
    return { input := .obj [("submit-pause", input)], result := .refused "invalid-params",
      events := [], random := [], post := encode s }
  let next := { s with lastOrder := i.order, pending := insertInput i s.pending, log := s.log ++ [i] }
  return applied (.obj [("submit-pause", input)]) next

private def dueAt (i : PausedInput) (minute millis : Nat) : Bool :=
  timeLe i.minute i.millis minute millis

private def pausedAdvance (fuel : Nat) (s : SessionState) (horizonMinute horizonMillis : Nat)
    : SessionState × Nat :=
  match fuel with
  | 0 => (s, 0)
  | fuel + 1 =>
    match s.pending with
    | [] => (s, 0)
    | i :: rest =>
      let eligible := i.after ≤ s.position && dueAt i horizonMinute horizonMillis &&
        (if s.paused then dueAt i s.minute s.millis else dueAt i s.minute s.millis)
      if eligible then
        let next : SessionState := { s with minute := (max s.minute i.minute),
          millis := (if i.minute > s.minute then i.millis else max s.millis i.millis),
          position := s.position + 1, paused := i.paused, pending := rest }
        let (post, work) := pausedAdvance fuel next horizonMinute horizonMillis
        (post, work + 1)
      else (s, 0)

private def matchSchema (j : J) (expected : String) : P Bool := do
  let ms ← obj j
  match ms.find? (·.1 == "schema") with
  | some (_, .str value) => return value == expected
  | _ => throw .wrongType

private def step (pre input : J) (_supply : List Nat) : P Answer := do
  unless (← matchSchema pre stateSchema) do return unsupportedAnswer input "schema-version"
  let s ← decode pre
  let ms ← obj input
  if ms.length != 1 then throw .wrongType
  match ms with
  | [("submit-pause", body)] => submit s body
  | [("advance", body)] => do
    let args ← obj body
    keysExact args ["budget", "horizon"]
    let (horizonMinute, horizonMillis) ← instantOf (← field args "horizon")
    let budget ← nat (← field args "budget")
    if budget == 0 ∨ timeLe horizonMinute horizonMillis s.minute s.millis == false then
      return { input, result := .refused "invalid-params", events := [], random := [], post := encode s }
    let (post, work) := pausedAdvance budget s horizonMinute horizonMillis
    if !post.paused then return unsupportedAnswer input "unpaused-world-work"
    let due := match post.pending with
      | i :: _ => i.after ≤ post.position && dueAt i post.minute post.millis
      | [] => false
    return applied input post (.obj [("more_due", .bool due),
      ("now", .obj [("minute", jn post.minute), ("subminute_millis", jn post.millis)]),
      ("work", jn work)])
  | [("checkpoint-restore", body)] => do
    let args ← obj body
    keysExact args []
    return applied input s
  | _ => throw .unknownOp

def domain : Domain :=
  { name := "session",
    init := fun params => do
      unless (← matchSchema params paramsSchema) do return unsupportedAnswer params "schema-version"
      let ms ← obj params
      keysExact ms ["players", "schema", "world"]
      let players ← nat (← field ms "players")
      if players < 2 ∨ 8 < players then return unsupportedAnswer params "population-size"
      let world ← field ms "world"
      let state : SessionState := { players, world }
      return applied params state,
    validate := fun state => do
      unless (← matchSchema state stateSchema) do return .unsupported "schema-version"
      let _ ← decode state
      return .applied (.obj []),
    step := step }

end Aincrad.Oracle.Ops.SessionOps
