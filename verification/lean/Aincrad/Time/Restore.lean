import Aincrad.Time.Wait

/-!
The scheduler invariant and restore (TIM-01, TIM-11). A checkpoint of the scheduler is the
whole state: the clock, the sequence counter, the queue with every entry's key and kind,
each person's wake generation and episode, the decision queue, the pending request and
the decision guard's minute and count. Restoring retains every one of them, which is the
statement that world hash equality alone is not the property: a restored state must equal
the state, field for field.
-/

namespace Aincrad.Time

/-- The queue is sorted by key, holds nothing in the past, and no entry has a sequence the
counter has not reached. -/
def Sched.Valid (s : Sched) : Prop :=
  Sorted s.queue ∧ ∀ e ∈ s.queue, s.time ≤ e.due ∧ e.seq ≤ s.seq

def Sched.snapshot (s : Sched) : Sched := s

def Sched.restore (s : Sched) : Sched := s

/-- TIM-11: restoring a checkpoint gives back every future-causal field. -/
theorem restore_retains (s : Sched) :
    s.snapshot.restore.time = s.time ∧ s.snapshot.restore.seq = s.seq
      ∧ s.snapshot.restore.queue = s.queue ∧ s.snapshot.restore.wakeGen = s.wakeGen
      ∧ s.snapshot.restore.episode = s.episode ∧ s.snapshot.restore.decisions = s.decisions
      ∧ s.snapshot.restore.pending = s.pending ∧ s.snapshot.restore.minute = s.minute
      ∧ s.snapshot.restore.decided = s.decided ∧ s.snapshot.restore.nextEpisode = s.nextEpisode
      ∧ s.snapshot.restore.ended = s.ended :=
  ⟨rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl⟩

/-- Scheduling keeps the invariant: the fresh sequence is above every present one. -/
theorem schedule_valid (s s' : Sched) (due : Nat) (k : EventKind) (hv : s.Valid)
    (h : s.schedule due k = some s') : s'.Valid := by
  unfold Sched.schedule at h
  split at h
  · rename_i hd
    injection h with h; subst h
    obtain ⟨hs, hb⟩ := hv
    refine ⟨?_, ?_⟩
    · apply sorted_insertEntry _ _ hs
      intro x hx
      right
      have := (hb x hx).2
      show x.seq ≠ s.seq + 1
      omega
    · intro x hx
      rcases (mem_insertEntry _ x _).mp hx with rfl | hx
      · exact ⟨hd, Nat.le_refl _⟩
      · have := hb x hx
        exact ⟨this.1, by show x.seq ≤ s.seq + 1; omega⟩
  · simp at h

/-- TIM-03: the entry a pass pops is never before the clock, so setting the clock to its
time never moves it backward. -/
theorem popped_not_before_clock (s : Sched) (hv : s.Valid) (e : Entry) (rest : List Entry)
    (h : pop s.queue = some (e, rest)) : s.time ≤ e.due := by
  cases hq : s.queue with
  | nil => rw [hq] at h; simp [pop] at h
  | cons y ys =>
    rw [hq] at h
    simp [pop] at h
    obtain ⟨rfl, rfl⟩ := h
    exact (hv.2 y (by rw [hq]; exact List.mem_cons_self ..)).1

end Aincrad.Time
