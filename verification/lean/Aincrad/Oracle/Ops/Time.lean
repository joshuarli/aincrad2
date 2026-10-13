import Aincrad.Oracle.Registry
import Aincrad.Time.Restore

/-!
The oracle side of the `time` domain: JSON codecs around the scheduler model in
`Aincrad.Time`. The projection is lossless for the model and canonical.
-/

namespace Aincrad.Oracle.Ops.TimeOps

open Aincrad.Time

private def paramsSchema := "time.params/1"
private def stateSchema := "time/1"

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

private def str (j : J) : P String :=
  match j with
  | .str s => pure s
  | _ => throw .wrongType

private def jn (n : Nat) : J := .num (toString n)

private structure RulesRow where
  each : Nat
  cap : Nat
  rejected : Nat
  waitMax : Nat
  waitMin : Nat

private def rulesOf (j : J) : P RulesRow := do
  let ms ← obj j
  keysExact ms ["decisions_each", "episode_cap", "rejected_wait", "wait_max", "wait_min"]
  return { each := ← nat (← field ms "decisions_each"), cap := ← nat (← field ms "episode_cap"),
           rejected := ← nat (← field ms "rejected_wait"), waitMax := ← nat (← field ms "wait_max"),
           waitMin := ← nat (← field ms "wait_min") }

private def entryOf (j : J) : P Entry := do
  let ms ← obj j
  match ← field ms "kind" with
  | .str "wake" =>
    keysExact ms ["due", "generation", "kind", "player", "seq"]
    return ⟨← nat (← field ms "due"), ← nat (← field ms "seq"),
      .wake (← nat (← field ms "player")) (← nat (← field ms "generation"))⟩
  | .str "day-start" =>
    keysExact ms ["due", "kind", "seq"]
    return ⟨← nat (← field ms "due"), ← nat (← field ms "seq"), .dayStart⟩
  | .str "condition-end" =>
    keysExact ms ["condition", "due", "ends", "kind", "player", "seq"]
    return ⟨← nat (← field ms "due"), ← nat (← field ms "seq"),
      .conditionEnd (← nat (← field ms "player")) (← nat (← field ms "condition"))
        (← nat (← field ms "ends"))⟩
  | .str "other" =>
    keysExact ms ["due", "kind", "name", "seq"]
    return ⟨← nat (← field ms "due"), ← nat (← field ms "seq"), .other (← str (← field ms "name"))⟩
  | _ => throw .wrongType

private def entryJ (e : Entry) : J :=
  match e.kind with
  | .wake p g => .obj [("due", jn e.due), ("generation", jn g), ("kind", .str "wake"),
      ("player", jn p), ("seq", jn e.seq)]
  | .dayStart => .obj [("due", jn e.due), ("kind", .str "day-start"), ("seq", jn e.seq)]
  | .conditionEnd p c u => .obj [("condition", jn c), ("due", jn e.due), ("ends", jn u),
      ("kind", .str "condition-end"), ("player", jn p), ("seq", jn e.seq)]
  | .other name => .obj [("due", jn e.due), ("kind", .str "other"), ("name", .str name),
      ("seq", jn e.seq)]

private structure PRow where
  alive : Bool
  episode : Option (Nat × Nat)
  gen : Nat

private def playerRow (j : J) : P PRow := do
  let ms ← obj j
  keysExact ms ["alive", "episode", "wake_gen"]
  let ep ← (match ← field ms "episode" with
    | .null => pure none
    | e => do
      let em ← obj e
      keysExact em ["ends", "id"]
      return some (← nat (← field em "id"), ← nat (← field em "ends")))
  return { alive := ← bool (← field ms "alive"), episode := ep, gen := ← nat (← field ms "wake_gen") }

private def mkSched (r : RulesRow) (players : List PRow) (time seq : Nat) (queue : List Entry)
    (decisions : List Nat) (pending : Option (Nat × Nat × Nat)) (nextEpisode minute decided : Nat)
    (ended : Bool) : Sched :=
  let pa := players.toArray
  let d : PRow := { alive := true, episode := none, gen := 0 }
  { nPlayers := players.length, time, seq, queue
    alive := fun p => (pa.getD p d).alive
    wakeGen := fun p => (pa.getD p d).gen
    episode := fun p => (pa.getD p d).episode
    decisions, pending, nextEpisode, minute, decided, ended
    limit := r.each * players.length, waitMin := r.waitMin, waitMax := r.waitMax
    episodeCap := r.cap, rejectedWait := r.rejected }

private def encode (s : Sched) (r : RulesRow) : J :=
  .obj [("decided", jn s.decided), ("decisions", .arr (s.decisions.map jn)),
    ("ended", .bool s.ended), ("minute", jn s.minute), ("next_episode", jn s.nextEpisode),
    ("pending", match s.pending with
      | some (p, sq, a) => .obj [("attempt", jn a), ("player", jn p), ("seq", jn sq)]
      | none => .null),
    ("players", .arr ((List.range s.nPlayers).map fun p =>
      .obj [("alive", .bool (s.alive p)),
        ("episode", match s.episode p with
          | some (id, ends) => .obj [("ends", jn ends), ("id", jn id)]
          | none => .null),
        ("wake_gen", jn (s.wakeGen p))])),
    ("queue", .arr (s.queue.map entryJ)),
    ("rules", .obj [("decisions_each", jn r.each), ("episode_cap", jn r.cap),
      ("rejected_wait", jn r.rejected), ("wait_max", jn r.waitMax), ("wait_min", jn r.waitMin)]),
    ("schema", .str stateSchema), ("seq", jn s.seq), ("time", jn s.time)]

private def decode (j : J) : P (Sched × RulesRow) := do
  let ms ← obj j
  keysExact ms ["decided", "decisions", "ended", "minute", "next_episode", "pending", "players",
    "queue", "rules", "schema", "seq", "time"]
  let r ← rulesOf (← field ms "rules")
  let players ← (arr (← field ms "players")).bind (·.mapM playerRow)
  let queue ← (arr (← field ms "queue")).bind (·.mapM entryOf)
  let pending ← (match ← field ms "pending" with
    | .null => pure none
    | p => do
      let pm ← obj p
      keysExact pm ["attempt", "player", "seq"]
      return some (← nat (← field pm "player"), ← nat (← field pm "seq"), ← nat (← field pm "attempt")))
  let s := mkSched r players (← nat (← field ms "time")) (← nat (← field ms "seq")) queue
    (← (arr (← field ms "decisions")).bind (·.mapM nat)) pending (← nat (← field ms "next_episode"))
    (← nat (← field ms "minute")) (← nat (← field ms "decided")) (← bool (← field ms "ended"))
  return (s, r)

private def hasSchema (j : J) (name : String) : P Bool := do
  let ms ← obj j
  match ms.find? (·.1 == "schema") with
  | some (_, .str s) => return s == name
  | _ => throw .wrongType

private def unsupportedAnswer (input : J) (f : String) : Answer :=
  { input, result := .unsupported f, events := [], random := [], post := .null }

private def initOp (params : J) : P Answer := do
  unless (← hasSchema params paramsSchema) do return unsupportedAnswer params "schema-version"
  let ms ← obj params
  keysExact ms ["dead", "decisions", "players", "queue", "rules", "schema", "seq"]
  let count ← nat (← field ms "players")
  if count < 2 ∨ 8 < count then return unsupportedAnswer params "population-size"
  let r ← rulesOf (← field ms "rules")
  let entries ← (arr (← field ms "queue")).bind (·.mapM entryOf)
  let queue := entries.foldl (fun q e => insertEntry e q) []
  let dead ← (arr (← field ms "dead")).bind (·.mapM nat)
  let players := (List.range count).map fun p =>
    ({ alive := !dead.contains p, episode := none, gen := 0 } : PRow)
  let s := mkSched r players 0 (← nat (← field ms "seq")) queue
    (← (arr (← field ms "decisions")).bind (·.mapM nat)) none 0 0 0 false
  return { input := params, result := .applied (.obj []), events := [], random := [],
           post := encode s r }

private def validateOp (state : J) : P ResultClass := do
  unless (← hasSchema state stateSchema) do return .unsupported "schema-version"
  let (s, _) ← decode state
  if s.queue.any (fun e => e.due < s.time) then return .refused "queue-past"
  return .applied (.obj [])

private def stepOp (pre input : J) (_supply : List Nat) : P Answer := do
  unless (← hasSchema pre stateSchema) do return unsupportedAnswer input "schema-version"
  let (s, r) ← decode pre
  let [(name, body)] ← obj input | throw .wrongType
  let a ← obj body
  let finish (s' : Sched) (res : ResultClass) : Answer :=
    { input, result := res, events := [], random := [], post := encode s' r }
  let ranFail (s' : Sched) (c : String) : Answer :=
    if c.startsWith "unsupported:" then unsupportedAnswer input (c.drop 12).toString
    else { input, result := .integrityFailure c, events := [], random := [], post := .null }
  let preamble (s : Sched) (u : Nat) : Sched :=
    let runnable := !s.ended && s.pending.isNone
    let due := !s.decisions.isEmpty || (match s.queue with | e :: _ => decide (e.due ≤ u) | [] => false)
    if runnable && due then { s with minute := s.time, decided := 0 } else s
  match name with
  | "run-until" =>
    keysExact a ["to"]
    let u ← nat (← field a "to")
    if u < s.time then return unsupportedAnswer input "backward-clock"
    let (s', _, st) := (preamble s u).advance u 4294967295
    match st with
    | .failed c => return ranFail s' c
    | _ => return finish s' (.applied (.obj []))
  | "advance-until-external" =>
    keysExact a []
    let (s', _, st) := (preamble s untilMax).advance untilMax 4294967295
    match st with
    | .failed c => return ranFail s' c
    | _ =>
      let who := match s'.pending with | some (p, _, _) => jn p | none => J.null
      return finish s' (.applied (.obj [("pending", who)]))
  | "advance-bounded" =>
    keysExact a ["budget", "to"]
    let u ← nat (← field a "to")
    let b ← nat (← field a "budget")
    if u < s.time then return unsupportedAnswer input "backward-clock"
    let (s', w, st) := s.advance u b
    match st with
    | .failed c => return ranFail s' c
    | _ => return finish s' (.applied (.obj [("work", jn w)]))
  | "submit-wait" =>
    keysExact a ["minutes", "player"]
    let m ← nat (← field a "minutes")
    if 65535 < m then throw .outOfRange
    let p ← nat (← field a "player")
    let (s', refused) := s.submitWait p m
    return finish s' (if refused then .refused "invalid-params" else .applied (.obj []))
  | "restore" =>
    keysExact a []
    return finish s.snapshot.restore (.applied (.obj []))
  | _ => throw .unknownOp

def domain : Domain :=
  { name := "time", init := initOp, validate := validateOp, step := stepOp }

end Aincrad.Oracle.Ops.TimeOps
