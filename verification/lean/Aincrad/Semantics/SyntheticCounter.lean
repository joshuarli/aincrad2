import Aincrad.Semantics.Outcome

/-!
A tiny synthetic domain used only to prove the conformance modes: a bounded counter
with an applied step, ordinary refusals, a waiting and an ending step, an injected
random draw and a checkpoint. It models no part of the engine.
-/

namespace Aincrad.Semantics.SyntheticCounter

structure Counter where
  count : Int
  limit : Int
  log : Nat
  deriving Repr, DecidableEq

inductive Refusal where
  | limitNotPositive | startOutOfRange | negativeAmount | overLimit | boundNotPositive
  deriving Repr, DecidableEq

def Refusal.id : Refusal → String
  | .limitNotPositive => "limit-not-positive"
  | .startOutOfRange => "start-out-of-range"
  | .negativeAmount => "negative-amount"
  | .overLimit => "over-limit"
  | .boundNotPositive => "bound-not-positive"

/-- The validity rule: a positive limit and a count within it. -/
def Counter.valid (c : Counter) : Bool := 1 ≤ c.limit && 0 ≤ c.count && c.count ≤ c.limit

def init (limit start : Int) : Except Refusal Counter :=
  if limit ≤ 0 then .error .limitNotPositive
  else if start < 0 || limit < start then .error .startOutOfRange
  else .ok { count := start, limit, log := 0 }

inductive Input where
  | add (n : Int)
  | reset
  | roll (bound : Int)
  | wait
  | finish
  | checkpoint
  deriving Repr, DecidableEq

inductive Event where
  | added (count n : Int)
  | reset
  | finished
  | checkpoint
  deriving Repr, DecidableEq

/-- One step: the next state, the result class (the applied value is the new count
when the step produces one), the events in order, and the draws the step made as
`(bound, value)`. -/
structure StepOut where
  state : Counter
  outcome : Outcome (Option Int) Refusal Empty
  events : List Event
  draws : List (Int × Nat)

private def refuse (c : Counter) (r : Refusal) (draws : List (Int × Nat) := []) : StepOut :=
  { state := c, outcome := .refused r, events := [], draws }

private def addAmount (c : Counter) (n : Int) (draws : List (Int × Nat)) : StepOut :=
  if n < 0 then refuse c .negativeAmount draws
  else if c.limit < c.count + n then refuse c .overLimit draws
  else
    { state := { c with count := c.count + n, log := c.log + 1 }
      outcome := .applied (some (c.count + n))
      events := [.added (c.count + n) n]
      draws }

/-- `none` is a step that needed a random value the case did not supply. -/
def step (c : Counter) (i : Input) (supply : List Nat) : Option StepOut :=
  match i with
  | .add n => some (addAmount c n [])
  | .reset =>
    some { state := { c with count := 0, log := c.log + 1 }
           outcome := .applied none, events := [.reset], draws := [] }
  | .roll bound =>
    if bound ≤ 0 then some (refuse c .boundNotPositive)
    else match supply with
      | [] => none
      | v :: _ => some (addAmount c (Int.ofNat (v % bound.toNat)) [(bound, v)])
  | .wait => some { state := c, outcome := .yielded, events := [], draws := [] }
  | .finish => some { state := c, outcome := .ended, events := [.finished], draws := [] }
  | .checkpoint =>
    some { state := c, outcome := .applied none, events := [.checkpoint], draws := [] }

theorem step_add_applied (c : Counter) (n : Int) (h0 : 0 ≤ n) (h : c.count + n ≤ c.limit) :
    (step c (.add n) []).map (·.state.count) = some (c.count + n) := by
  simp [step, addAmount, Int.not_lt.mpr h0, Int.not_lt.mpr h]

end Aincrad.Semantics.SyntheticCounter
