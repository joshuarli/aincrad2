import Aincrad.Time.Queue

/-!
The world scheduler for worlds whose people are all decided from outside (TIM-01 to
TIM-07, TIM-10, TIM-11). One iteration of the engine's loop is `iterate`; a bounded
advance is that iteration repeated under a work budget, so splitting a budget leaves
the normalized trace and the final state as they were (TIM-10). A wake is stale when its
generation is not the person's current one and then changes nothing (TIM-04). A decision
guard that trips is a failure, never progress (TIM-07).
-/

namespace Aincrad.Time

structure Sched where
  nPlayers : Nat
  time : Nat
  seq : Nat
  queue : List Entry
  alive : Nat → Bool
  wakeGen : Nat → Nat
  /-- The episode a person is in: its identity and when it ends. -/
  episode : Nat → Option (Nat × Nat)
  decisions : List Nat
  /-- Who is asked, the sequence of the request, and how many times it was refused. -/
  pending : Option (Nat × Nat × Nat)
  nextEpisode : Nat
  /-- The minute the decision guard counts in, and the decisions made in it. -/
  minute : Nat
  decided : Nat
  ended : Bool
  /-- Decisions one minute may hold before the guard trips. -/
  limit : Nat
  waitMin : Nat
  waitMax : Nat
  episodeCap : Nat
  /-- The wait taken by a person whose turn was refused three times. -/
  rejectedWait : Nat

/-- The clock value no minute reaches; an advance to it means "until someone is asked". -/
def untilMax : Nat := 4294967295

inductive Outcome where
  | stopped
  | went (work : Nat)
  /-- A guard of the model or the engine failed; the class names it. -/
  | failed (cls : String)
  /-- The model does not state the entry it met. -/
  | unsupported (feature : String)

/-- Schedule an entry: the sequence is allocated once and the time may not be in the past. -/
def Sched.schedule (s : Sched) (due : Nat) (k : EventKind) : Option Sched :=
  if s.time ≤ due then
    some { s with seq := s.seq + 1, queue := insertEntry ⟨due, s.seq + 1, k⟩ s.queue }
  else none

/-- A decision for `p`: someone decided from outside is asked and the world waits. -/
def Sched.decide (s : Sched) (p : Nat) : Sched :=
  if s.alive p then { s with pending := some (p, s.seq, 0) } else s

/-- One pass of the loop under `until`. `none` means the pass stopped the advance. -/
def Sched.iterate (s : Sched) (until_ : Nat) : Sched × Outcome :=
  if s.ended = true ∨ s.pending ≠ none then (s, .stopped)
  else
    match s.decisions with
    | p :: rest =>
      let s1 : Sched := if s.minute ≠ s.time then { s with minute := s.time, decided := 0 } else s
      let s2 : Sched := { s1 with decisions := rest, decided := s1.decided + 1 }
      if s.limit < s2.decided then (s2, .failed "decision-guard")
      else (s2.decide p, .went 1)
    | [] =>
      match s.queue with
      | [] =>
        if s.time < until_ ∧ until_ ≠ untilMax then ({ s with time := until_ }, .stopped)
        else (s, .stopped)
      | e :: rest =>
        if until_ < e.due then ({ s with time := until_ }, .stopped)
        else
          let s1 : Sched := { s with time := e.due, queue := rest }
          match e.kind with
          | .wake p g =>
            if s1.wakeGen p = g then
              let s2 : Sched := { s1 with episode := fun q => if q = p then none else s1.episode q }
              let s3 : Sched := if s2.alive p then { s2 with decisions := [p] } else s2
              match s3.decisions with
              | q :: r =>
                ({ s3 with decisions := r, pending := some (q, e.seq, 0) }, .went 1)
              | [] => (s3, .went 1)
            else (s1, .went 1)
          | .dayStart => (s, .unsupported "day-start")
          | .conditionEnd .. => (s, .unsupported "condition-end")
          | .other .. => (s, .unsupported "other-event")

inductive Status where
  /-- The work budget ran out; the clock did not move. -/
  | budget
  /-- The advance stopped of itself: a decision is pending, the run ended, or nothing is due
  before the horizon. -/
  | stopped
  | failed (cls : String)
  deriving DecidableEq, Repr

/-- Run up to `budget` passes. The work is what was consumed. -/
def Sched.advance (s : Sched) (until_ : Nat) : Nat → Sched × Nat × Status
  | 0 => (s, 0, .budget)
  | b + 1 =>
    match s.iterate until_ with
    | (s', .stopped) => (s', 0, .stopped)
    | (s', .went w) =>
      let r := s'.advance until_ b
      (r.1, w + r.2.1, r.2.2)
    | (s', .failed c) => (s', 0, .failed c)
    | (s', .unsupported f) => (s', 0, .failed ("unsupported:" ++ f))

/-- TIM-10: splitting a work budget does not change the trace or the final state. An
advance that stopped of itself or failed in the first part is final. -/
theorem advance_split (u : Nat) : ∀ (b1 b2 : Nat) (s : Sched),
    s.advance u (b1 + b2) =
      match s.advance u b1 with
      | (s1, w1, .budget) =>
        let r := s1.advance u b2
        (r.1, w1 + r.2.1, r.2.2)
      | other => other := by
  intro b1
  induction b1 with
  | zero =>
    intro b2 s
    simp [Sched.advance]
  | succ b ih =>
    intro b2 s
    have e1 : b + 1 + b2 = (b + b2) + 1 := by omega
    rw [e1]
    simp only [Sched.advance]
    cases hi : s.iterate u with
    | mk s' o =>
      cases o
      · simp
      · rename_i w
        dsimp only
        have := ih b2 s'
        rw [this]
        cases hr : s'.advance u b with
        | mk s'' rest =>
          obtain ⟨w', st⟩ := rest
          cases st <;> simp [Nat.add_assoc]
      · simp
      · simp

/-- TIM-07: a decision that would exceed the minute's allowance is a failure that stops the
advance; it is never counted as work. -/
theorem guard_trips_as_failure (s : Sched) (u p : Nat) (rest : List Nat)
    (hn : ¬ (s.ended = true ∨ s.pending ≠ none)) (hd : s.decisions = p :: rest)
    (hm : s.minute = s.time) (hl : s.limit < s.decided + 1) :
    (s.advance u 1).2.2 = .failed "decision-guard" := by
  simp only [Sched.advance, Sched.iterate, hn, hd, hm]
  simp [hl]

end Aincrad.Time
