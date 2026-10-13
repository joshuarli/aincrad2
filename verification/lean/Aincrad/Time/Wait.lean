import Aincrad.Time.Scheduler

/-!
Starting work and answering a request (TIM-04, TIM-07, TIM-09 for the controller that
is asked). A wait is the only work the time domain starts: it begins an episode, bumps
the person's wake generation (superseding any earlier wake) and schedules the wake after
a positive duration. A turn refused three times is replaced by the standing fallback
wait, so time moves on without the person.
-/

namespace Aincrad.Time

/-- Begin a wait of `minutes`. The only failure is a refused length. -/
def Sched.startWait (s : Sched) (p minutes : Nat) : Option Sched :=
  if minutes = 0 ∨ min minutes s.episodeCap < s.waitMin ∨ s.waitMax < min minutes s.episodeCap then none
  else
    let d := min minutes s.episodeCap
    let g := s.wakeGen p + 1
    let s1 : Sched :=
      { s with wakeGen := fun q => if q = p then g else s.wakeGen q
               episode := fun q => if q = p then some (s.nextEpisode, s.time + d) else s.episode q
               nextEpisode := s.nextEpisode + 1 }
    s1.schedule (s.time + d) (.wake p g)

/-- Answer the pending request with a wait. `refused` is whether the turn was refused. -/
def Sched.submitWait (s : Sched) (p minutes : Nat) : Sched × Bool :=
  match s.pending with
  | some (q, sq, attempt) =>
    if q ≠ p then (s, true)
    else
      match s.startWait p minutes with
      | some s' => ({ s' with pending := none }, false)
      | none =>
        if 2 ≤ attempt then
          let s1 : Sched := { s with pending := none }
          match s1.startWait p s.rejectedWait with
          | some s2 => (s2, true)
          | none => (s1, true)
        else ({ s with pending := some (q, sq, attempt + 1) }, true)
  | none => (s, true)

/-- A positive-length wait's wake lies strictly in the future: the clock must move. -/
theorem startWait_wake_in_future (s s' : Sched) (p m : Nat) (hmin : 1 ≤ s.waitMin)
    (h : s.startWait p m = some s') : s.time < s.time + min m s.episodeCap := by
  unfold Sched.startWait at h
  split at h
  · simp at h
  · have : ¬ (min m s.episodeCap < s.waitMin) := by omega
    omega

/-- TIM-04: a wake whose generation is not the person's current one changes nothing but
the clock and the queue: no episode ends, nobody is asked. -/
theorem stale_wake_inert (s : Sched) (u : Nat) (e : Entry) (rest : List Entry) (p g : Nat)
    (hn : ¬ (s.ended = true ∨ s.pending ≠ none)) (hd : s.decisions = [])
    (hq : s.queue = e :: rest) (hk : e.kind = .wake p g) (hdue : ¬ u < e.due)
    (hstale : s.wakeGen p ≠ g) :
    (s.iterate u).1.episode = s.episode ∧ (s.iterate u).1.decisions = s.decisions
      ∧ (s.iterate u).1.pending = s.pending ∧ (s.iterate u).1.wakeGen = s.wakeGen := by
  simp only [Sched.iterate, hn, hd, hq, hk, hdue, hstale, if_false, ite_false]
  simp

/-- TIM-01 and TIM-03: scheduling allocates a fresh sequence and never goes backward. -/
theorem schedule_fresh (s s' : Sched) (due : Nat) (k : EventKind) (h : s.schedule due k = some s') :
    s'.seq = s.seq + 1 ∧ s.time ≤ due ∧ s'.time = s.time := by
  unfold Sched.schedule at h
  split at h
  · injection h with h; subst h; exact ⟨rfl, by omega, rfl⟩
  · simp at h

end Aincrad.Time
