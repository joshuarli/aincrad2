import Aincrad.Battle.FightInput
import Aincrad.Battle.Theorems

/-!
Registered statements about the timeline: targeting, interception, reach, the rebinding
token, source loss, released work, the decisive fall and the order of occurrences.
-/

namespace Aincrad.Battle

/-! ### BTL-07: restricted versus preferred targeting -/

/-- A part a restricted ability selects at its start carries the restricting tag and is
eligible for it: a preferred part is never a part the ability could not strike. -/
theorem selectPart_is_eligible (fp : FightPack) (s : FS) (t : Nat) (ab : AbilityDef)
    (aim : Option Nat) (p : Nat) (h : selectPart fp s t ab aim = some p) :
    partReason fp s t ab p = none := by
  unfold selectPart at h
  cases hr : ab.restricted with
  | none => simp [hr] at h
  | some tag =>
    simp only [hr, Option.bind_some] at h
    have := List.mem_of_find?_eq_some h
    unfold eligibleParts at this
    simp only [List.mem_filter, Option.isNone_iff_eq_none] at this
    exact this.2

/-- An ineligible chosen part is not replaced: a blow whose chosen part cannot be struck
finds nothing, it does not fall back to another part. -/
theorem locate_ineligible_part_is_none (fp : FightPack) (s : FS) (t : Nat) (ab : Option AbilityDef)
    (p : Nat) (h : locateEligible fp s t ab p = false) : locate fp s t ab (some p) = .ok none := by
  unfold locate; simp [h]

/-- A part that is gone is never eligible, however the blow is aimed. -/
theorem gone_part_is_not_eligible (fp : FightPack) (s : FS) (t : Nat) (ab : Option AbilityDef)
    (p : Nat) (f : Fighter) (hf : s.fs[t]? = some f) (hg : f.cond p = .gone) :
    locateEligible fp s t ab p = false := by
  unfold locateEligible
  cases fp.pk.body.part? p <;> simp [hf, hg]

/-- The weighted parts a blow may land on are all eligible. -/
theorem weighted_parts_are_eligible (fp : FightPack) (s : FS) (t : Nat) (ab : Option AbilityDef)
    (p : Nat) (h : p ∈ locateWeighted fp s t ab) : locateEligible fp s t ab p = true := by
  unfold locateWeighted at h
  simp only [List.mem_filter, Bool.and_eq_true] at h
  exact h.2.1

/-! ### BTL-08: who may step in front of a blow -/

/-- An interceptor is another fighter of the target's side whose ward covers the target
and has not run out, standing in the target's band. -/
theorem interceptor_is_a_ward_keeper (s : FS) (attacker target p : Nat)
    (h : interceptor s attacker target = some p) :
    p ≠ target ∧ p ≠ attacker ∧ s.sideOf p = s.sideOf target ∧
      ((s.fx? p).bind (·.protecting)).any (fun (w, u) => w = target && s.now < u) = true ∧
      s.life p = .active := by
  unfold interceptor at h
  have := List.find?_some h
  simp only [Bool.and_eq_true, bne_iff_ne, ne_eq, decide_eq_true_eq, beq_iff_eq] at this
  obtain ⟨⟨⟨⟨⟨h1, h2⟩, h3⟩, h4⟩, _⟩, h6⟩ := this
  exact ⟨h1, h2, h3, h4, by simpa using h6⟩

/-! ### BTL-10: the rebinding token -/

/-- An occurrence queued under a clock's earlier generation is ignored when it comes. -/
theorem ready_with_a_stale_generation_is_ignored (fp : FightPack) (s : FS) (a c gen : Nat)
    (k : Clock) (hk : (s.fx? a).bind (·.clock? c) = some k) (f : Fighter) (hf : s.fs[a]? = some f)
    (hg : k.generation ≠ gen) : s.ready fp a c gen = s := by
  unfold FS.ready
  simp [hk, hf, hg]

theorem resolve_with_a_stale_generation_is_ignored (fp : FightPack) (s : FS) (a c gen : Nat)
    (k : Clock) (hk : (s.fx? a).bind (·.clock? c) = some k) (hg : k.generation ≠ gen) :
    s.resolveAction fp a c gen = .ok s := by
  unfold FS.resolveAction
  simp [hk, hg]
  rfl

/-- The source generation a controller may name is the constant 0: any other is stale,
whatever else the intent says. -/
theorem nonzero_generation_is_stale (fp : FightPack) (s : FS) (i : Submit) (a c : Nat) (x : FX)
    (kn : Known) (hov : s.over = false) (hp : s.pending = some (a, c)) (ha : s.actorId a = i.actor)
    (hx : s.fx? a = some x) (hk : x.known[i.instance_]? = some kn)
    (hv : ((s.fs[a]?).any fun f => f.visual fp.pk) = true) (hg : i.generation ≠ 0) :
    s.submit fp i = .error "stale-source" := by
  unfold FS.submit
  simp [hov, hp, ha, hx, hk, hv, hg]
  rfl

/-! ### BTL-12: what a source's loss may and may not end -/

/-- A released projectile is never retired because its source was lost: the check that
retires work after every occurrence only reaches the sustained kind. -/
theorem cancelInvalidWork_keeps_projectiles (fp : FightPack) (i : Nat) (w : Work) (travel : Nat)
    (hd : (fp.ability? w.action.ability).map (fun (d : AbilityDef) => d.delivery) =
      some (Delivery.projectile travel)) :
    ∀ (l : List Nat) (s : FS), s.work[i]? = some (some w) →
      (l.foldl (FS.invalidStep fp) s).work[i]? = some (some w) := by
  intro l
  induction l with
  | nil => intro s h; simpa using h
  | cons j js ih =>
    intro s h
    simp only [List.foldl_cons]
    apply ih
    unfold FS.invalidStep
    cases hj : s.work[j]?.bind id with
    | none => simpa [hj] using h
    | some w' =>
      simp only [hj]
      cases hdel : (fp.ability? w'.action.ability).map (fun (d : AbilityDef) => d.delivery) with
      | none => simpa [hdel] using h
      | some d =>
        cases d with
        | contact => simpa [hdel] using h
        | projectile t => simpa [hdel] using h
        | sustained n =>
          simp only [hdel]
          by_cases hv : s.workValid fp w' = true
          · simpa [hv] using h
          · have hne : j ≠ i := by
              intro hji
              subst hji
              rw [h] at hj
              simp at hj
              subst hj
              rw [hdel] at hd
              cases hd
            have : s.retire j = { s with work := setAt s.work j none } := rfl
            simp only [hv, Bool.false_eq_true, if_false, this]
            simp only [setAt, List.getElem?_set]
            simp [hne, h]

/-! ### BTL-16: the decisive fall and the tide -/

/-- A fall never takes the tide outside its bound. -/
theorem moveTide_bounded (fp : FightPack) (s : FS) (shift : Int)
    (hb : 0 ≤ fp.tideBound) (h : -fp.tideBound ≤ s.tide ∧ s.tide ≤ fp.tideBound) :
    -fp.tideBound ≤ (s.moveTide fp shift).tide ∧ (s.moveTide fp shift).tide ≤ fp.tideBound := by
  unfold FS.moveTide clampI
  by_cases h0 : shift = 0
  · simp [h0, h]
  · simp only [h0, if_false]
    by_cases h1 : max (-fp.tideBound) (min fp.tideBound (s.tide + shift)) = s.tide
    · simp [h1, h]
    · simp only [h1, if_false]
      omega

theorem tideSign_third (n : Nat) (h : 2 ≤ n) : tideSign n = 0 := by
  match n, h with
  | k + 2, _ => rfl

/-- A side that is neither of the two in the tide's reckoning moves nothing. -/
theorem third_side_fall_moves_no_tide (fp : FightPack) (s : FS) (a : Nat)
    (h : 2 ≤ s.sideIndex (s.sideOf a)) : s.decisiveFall fp a = s := by
  unfold FS.decisiveFall
  rw [tideSign_third _ h]
  simp

/-- The milestone is consumed once: a fighter that is already dead is not felled again. -/
theorem fDie_dead_is_noop (fp : FightPack) (s : FS) (a : Nat) (f : Fighter) (x : FX)
    (hf : s.fs[a]? = some f) (hx : s.fx? a = some x) (hd : f.life = .dead) : s.fDie fp a = s := by
  unfold FS.fDie
  simp [hf, hx, hd]

/-- The tide rule: the surviving side's tide becomes `max(relative + step, surging)`
bounded above. Witnesses with the shipped numbers (step 25, surging 75, bound 100). -/
theorem tide_rule_witnesses :
    tideShift 25 75 100 0 1 = 75 ∧        -- from level: to surging
    tideShift 25 75 100 75 1 = 25 ∧       -- one more step, to the bound
    tideShift 25 75 100 100 1 = 0 ∧       -- at the bound: nothing
    tideShift 25 75 100 (-75) (-1) = -150 ∧  -- from the opposing maximum: across, to surging
    tideShift 25 75 1000 (-1000) 1 = 1075 := by  -- very negative, test bound 1000
  decide

/-! ### BTL-18: the order of occurrences -/

/-- Ties on tick, phase and source are broken by insertion order alone. -/
theorem occ_tie_is_insertion_order (a b : Occ) (ht : a.tick = b.tick) (hp : a.phase = b.phase)
    (hs : a.source = b.source) : a.lt b = decide (a.seq < b.seq) := by
  unfold Occ.lt
  simp [ht, hp, hs]

/-! ### BTL-09 and BTL-11 and BTL-17 -/

/-- Every target an area ability reaches, other than a self-targeting one's, is within the
ability's reach of where the actor stands. -/
theorem expand_stays_within_reach (fp : FightPack) (s : FS) (a : Nat) (ab : AbilityDef)
    (primary : Option Nat) (t : Nat) (hab : ab.target ≠ .own) (h : t ∈ s.expand fp a ab primary) :
    bandDist (s.band a) (s.band t) ≤ ab.reach := by
  unfold FS.expand at h
  have key : ∀ first, primary.filter (fun t => s.present t && decide (bandDist (s.band a) (s.band t) ≤ ab.reach)) = some first →
      bandDist (s.band a) (s.band first) ≤ ab.reach := by
    intro first hf
    cases primary with
    | none => simp at hf
    | some q =>
      simp only [Option.filter] at hf
      split at hf
      · rename_i hq
        simp only [Option.some.injEq] at hf
        subst hf
        simp only [Bool.and_eq_true, decide_eq_true_eq] at hq
        exact hq.2
      · simp at hf
  cases hT : ab.target with
  | own => exact absurd hT hab
  | enemy | ally =>
    all_goals
      simp only [hT] at h
      cases hS : ab.shape with
      | allies => simp only [hS, List.mem_filter, Bool.and_eq_true, decide_eq_true_eq] at h; exact h.2.2
      | enemies => simp only [hS, List.mem_filter, Bool.and_eq_true, decide_eq_true_eq] at h; exact h.2.2
      | single =>
        simp only [hS] at h
        cases hp : primary.filter (fun t => s.present t && decide (bandDist (s.band a) (s.band t) ≤ ab.reach)) with
        | none => simp [hp] at h
        | some first =>
          simp only [hp, List.mem_singleton] at h
          subst h
          exact key _ hp
      | row slot =>
        simp only [hS] at h
        cases hp : primary.filter (fun t => s.present t && decide (bandDist (s.band a) (s.band t) ≤ ab.reach)) with
        | none => simp [hp] at h
        | some first =>
          simp only [hp] at h
          by_cases hs : ((s.fx? first).map (·.slot)).getD 0 != slot
          · simp [hs] at h
          · simp only [hs, if_false, Bool.false_eq_true, List.mem_cons, List.mem_filter, Bool.and_eq_true, decide_eq_true_eq] at h
            rcases h with h | h
            · subst h; exact key _ hp
            · exact h.2.1.1.2
      | lane =>
        simp only [hS] at h
        cases hp : primary.filter (fun t => s.present t && decide (bandDist (s.band a) (s.band t) ≤ ab.reach)) with
        | none => simp [hp] at h
        | some first =>
          simp only [hp, List.mem_cons, List.mem_filter, Bool.and_eq_true, decide_eq_true_eq] at h
          rcases h with h | h
          · subst h; exact key _ hp
          · exact h.2.1.2

/-- An action already released is not cancelled by the loss of its source: it was past the
point of recall. -/
theorem released_action_survives_source_loss (fp : FightPack) (a : Nat) (s : FS) (c : Nat)
    (k : Clock) (act : Action) (hk : (s.fx? a).bind (·.clock? c) = some k)
    (hact : k.action = some act) (hr : act.released = true) : FS.lostStep fp a s c = s := by
  unfold FS.lostStep
  cases hf : s.fs[a]? with
  | none => simp [hk, hf]
  | some f => simp [hk, hf, hact, hr]

/-- A kill is credited only across sides. -/
theorem friendly_fall_credits_no_kill (s : FS) (killer fallenSide : Nat) (att : List Nat)
    (h : s.sideOf killer = fallenSide) : s.creditKill killer fallenSide att = s := by
  unfold FS.creditKill
  simp [h]

end Aincrad.Battle
