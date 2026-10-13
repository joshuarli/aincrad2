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

/-- A released projectile is never retired by the source-validity check for sustained work. -/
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

/-- The source-change check leaves a released action intact; field removal is a distinct
transition that cancels startup even after release. -/
theorem released_action_survives_part_or_gear_loss (fp : FightPack) (a : Nat) (s : FS) (c : Nat)
    (k : Clock) (act : Action) (hk : (s.fx? a).bind (·.clock? c) = some k)
    (hact : k.action = some act) (hr : act.released = true) : FS.lostStep fp a s c = s := by
  unfold FS.lostStep
  cases hf : s.fs[a]? with
  | none => simp [hk]
  | some f => simp [hk, hact, hr]

/-- Losing a source during startup routes the unreleased action through the same
interruption/reset transition used by the engine. The lost source is either an unusable
piece of gear or the clock's anchor part at Crippled or worse. -/
theorem unreleased_startup_source_loss_cancels (fp : FightPack) (a : Nat) (s : FS) (c : Nat)
    (k : Clock) (act : Action) (f : Fighter)
    (hk : (s.fx? a).bind (·.clock? c) = some k) (hf : s.fs[a]? = some f)
    (hact : k.action = some act) (hphase : k.phase = .startup)
    (hrel : act.released = false)
    (hlost : ((act.via.any fun v => (f.gear[v]?).any fun g => !g.usable) ||
      (k.part.any fun p => 2 ≤ (f.eff fp.pk p).rank)) = true) :
    FS.lostStep fp a s c = s.cancelAction fp a c 1 := by
  simp [FS.lostStep, hk, hf, hact, hphase, hrel, hlost]

/-- Cancellation consumes the old generation, enters recovery, removes the action,
preserves queued released work, and schedules the next readiness check. -/
theorem cancel_action_resets_clock_and_frames_work (fp : FightPack) (a c : Nat) (s : FS)
    (k : Clock) (act : Action) (hk : (s.fx? a).bind (·.clock? c) = some k)
    (hact : k.action = some act) :
    let after := s.cancelAction fp a c 1
    (after.fx? a).bind (·.clock? c) = some (Clock.mk k.part (k.generation + 1) .recovery (s.now + fp.floor) none) ∧
      after.fs = s.fs ∧ after.work = s.work ∧ after.pending = s.pending ∧
      after.now = s.now ∧ after.over = s.over ∧ after.horizon = s.horizon ∧
      after.tide = s.tide ∧ after.deaths = s.deaths ∧ after.friendly = s.friendly ∧
      after.phases = s.phases ∧ after.seq = s.seq + 1 ∧
      after.evs = s.evs ++ [.interrupted (s.actorId a) act.ability 1 (-1)] ∧
      after.queue = s.queue ++ [{ tick := s.now + fp.floor, phase := 6, source := source s a c, seq := s.seq, what := .ready a c (k.generation + 1) }] := by
  cases hfx : s.fx? a with
  | none => simp [hfx] at hk
  | some x =>
    have hxs : s.xs[a]? = some x := by
      unfold FS.fx? at hfx
      cases hraw : s.xs[a]? with
      | none => simp [hraw] at hfx
      | some x' => simp [hraw] at hfx; cases hfx; rfl
    have halt : a < s.xs.length := (List.getElem?_eq_some_iff.mp hxs).1
    have hidx : s.xs[a]'halt = x := (List.getElem?_eq_some_iff.mp hxs).2
    have hclock : x.clock? c = some k := by simpa [hfx] using hk
    have hlt : c < x.clocks.length := by
      unfold FX.clock? at hclock
      exact (List.getElem?_eq_some_iff.mp hclock).1
    have hindex : x.clocks[c]'hlt = k := by
      unfold FX.clock? at hclock
      exact (List.getElem?_eq_some_iff.mp hclock).2
    simp [FS.cancelAction, FS.resetClock, FS.schedule, FS.modClock, FS.modFX, FS.setFX,
      FS.emit, FS.actorId, source,
      FS.fx?, FX.clock?, setAt, hidx, halt, hlt, hindex, hact]

/-- A readiness occurrence cannot reopen a clock whose anchor remains Crippled or gone.
The result is independent of the action being absent after cancellation. -/
theorem ready_with_lost_anchor_is_ignored (fp : FightPack) (a c gen p : Nat) (s : FS)
    (k : Clock) (f : Fighter) (hk : (s.fx? a).bind (·.clock? c) = some k)
    (hf : s.fs[a]? = some f) (hgen : k.generation = gen)
    (hpart : k.part = some p) (hlost : 2 ≤ (f.eff fp.pk p).rank) :
    s.ready fp a c gen = s := by
  unfold FS.ready
  simp [hk, hf, hgen, hpart, hlost]

/-- The controller cannot begin another action before a readiness occurrence offers a turn. -/
theorem submit_without_pending_refuses (fp : FightPack) (s : FS) (i : Submit)
    (hover : s.over = false) (hpending : s.pending = none) :
    s.submit fp i = .error "not-your-turn" := by
  unfold FS.submit
  simp [hover, hpending]
  rfl

/-! ### BTL-11: unreleased source loss and future starts -/

def sourceLossAbility : AbilityDef :=
  { startup := 3, active := 0, recovery := 4, cooldown := 0, charges := 0,
    reach := 0, delivery := .contact, restricted := none, aimable := false, target := .own,
    shape := .single, effects := [], byDamage := false }

def sourceLossPack : FightPack :=
  { pk := referencePack, abilities := [sourceLossAbility],
    grants := [], sources := [0], wait := 0, tideStep := 0, tideSurging := 0,
    tideBound := 0, upkeep := 1, opening := 0, floor := 2, doctrines := 0, decisive := [] }

def sourceLossKnown : Known :=
  { ability := 0, via := none, clock := some 0, readyAt := 0, uses := 0 }

def sourceLossAction : Action :=
  { instance_ := 0, ability := 0, via := none, target := none, aim := none, part := none,
    started := 0, resolveAt := 3, released := false, sourcePart := some 0 }

def sourceLossState (phase : Phase) (action : Option Action) : FS :=
  let clock : Clock :=
    { part := some 0, generation := 0, phase, readyAt := 0, action }
  let x : FX :=
    { known := [sourceLossKnown], clocks := [clock], band := 0, slot := 0, protecting := none,
      lastAttacker := none, attackers := [], dealt := 0, kills := 0, assists := 0, lastHit := false,
      vitalityStart := 1000, woundBy := [], partBy := [] }
  { fs := [enterFighter referencePack (referenceActor 0 0 [])], xs := [x], now := 1, seq := 0,
    queue := [], pending := none, work := [], tide := 0, over := false, horizon := -1,
    deaths := [], friendly := 0, phases := [], evs := [] }

def sourceLossStartupState : FS := sourceLossState .startup (some sourceLossAction)

def sourceLossReadyState : FS := sourceLossState .idle none

def sourceLossSubmit : Submit :=
  { actor := 0, instance_ := 0, generation := 0, ability := 0, target := -1, part := -1,
    aim := -1 }

def releasedRemovalAbility : AbilityDef :=
  { sourceLossAbility with delivery := .projectile 2, target := .enemy }

def releasedRemovalPack : FightPack :=
  { sourceLossPack with abilities := [releasedRemovalAbility] }

def releasedRemovalAction : Action :=
  { sourceLossAction with target := some 1, resolveAt := 1, released := true }

def releasedRemovalClock : Clock :=
  { part := some 0, generation := 0, phase := .startup, readyAt := 1,
    action := some releasedRemovalAction }

def releasedRemovalIdleClock : Clock :=
  { part := some 0, generation := 0, phase := .idle, readyAt := 0, action := none }

def releasedRemovalActiveClock : Clock :=
  { part := some 0, generation := 4, phase := .active, readyAt := 2,
    action := some sourceLossAction }

def releasedRemovalFX (clock : Clock) : FX :=
  { known := [sourceLossKnown], clocks := [clock, releasedRemovalActiveClock], band := 0, slot := 0,
    protecting := none, lastAttacker := none, attackers := [], dealt := 0, kills := 0,
    assists := 0, lastHit := false, vitalityStart := 1000, woundBy := [], partBy := [] }

def releasedRemovalWork : Work :=
  { actor := 0, clock := 0, action := releasedRemovalAction, until_ := 3,
    sourceGeneration := 0 }

def releasedSameTickFallState : FS :=
  { sourceLossReadyState with
    fs := [enterFighter referencePack (referenceActor 0 0 []),
      enterFighter referencePack (referenceActor 1 1 [])],
    xs := [releasedRemovalFX releasedRemovalClock,
      releasedRemovalFX releasedRemovalIdleClock],
    now := 1, work := [some releasedRemovalWork] }

def releasedSameTickFallOutcome : FS :=
  releasedSameTickFallState.fDie releasedRemovalPack 0

/-- A same-tick fall cancels an action already released from startup. -/
theorem fall_cancels_due_released_startup :
    (releasedSameTickFallOutcome.fx? 0).map (·.clocks) =
        some [Clock.mk (some 0) 2 .idle 3 none, Clock.mk (some 0) 5 .idle 2 none] := by
  decide

def releasedProjectileImpact : FS :=
  { releasedSameTickFallOutcome with
    work := [none],
    evs := releasedSameTickFallOutcome.evs ++ [.resolved 0 0] }

/-- The same fall leaves already launched projectile work intact; that work can resolve
after its launcher's death. -/
theorem fall_preserves_and_resolves_launched_projectile :
    releasedSameTickFallOutcome.work = [some releasedRemovalWork] ∧
      releasedSameTickFallOutcome.resolveWork releasedRemovalPack 0 =
        .ok releasedProjectileImpact := by
  constructor
  · rfl
  · rfl

/-- A concrete living fighter loses its clock anchor in startup: cancellation advances the
generation, records the interruption, and schedules readiness, but that occurrence cannot
offer a turn while the anchor remains lost. -/
theorem lost_anchor_cancels_and_blocks_future_start :
    let lost := FS.fSetCondition sourceLossPack sourceLossStartupState 0 none 0 .crippled
    ((lost.fx? 0).bind (·.clock? 0)).map (fun k => (k.generation, k.phase, k.action)) =
        some (1, .recovery, none) ∧
      lost.pending = none ∧
      (FS.ready sourceLossPack lost 0 0 1).pending = none := by
  decide

/-- With the lost-anchor readiness occurrence consumed, the controller has no turn to
submit against. -/
theorem lost_anchor_submit_is_refused :
    let lost := FS.fSetCondition sourceLossPack sourceLossStartupState 0 none 0 .crippled
    (FS.ready sourceLossPack lost 0 0 1).submit sourceLossPack sourceLossSubmit =
      .error "not-your-turn" := by
  apply submit_without_pending_refuses
  · decide
  · exact lost_anchor_cancels_and_blocks_future_start.2.2

/-- Positive control: with the same actor and clock but a sound anchor, readiness offers the
turn and the valid controller input begins an action. -/
theorem intact_anchor_allows_future_start :
    let ready := FS.ready sourceLossPack sourceLossReadyState 0 0 0
    ready.pending = some (0, 0) ∧
      match ready.submit sourceLossPack sourceLossSubmit with
      | .error _ => False
      | .ok begun =>
        ((begun.fx? 0).bind (·.clock? 0)).any fun k =>
          (k.phase = .startup && k.action.any fun act => act.ability = 0) = true := by
  refine ⟨by decide, ?_⟩
  rfl

/-- A source lost after readiness is queued leaves that turn pending, and submission can
still begin startup in the model; the public boundary/control interleaving is unproved. -/
theorem queued_turn_then_source_loss_starts_action :
    let queued := FS.ready sourceLossPack sourceLossReadyState 0 0 0
    let lost := FS.fSetCondition sourceLossPack queued 0 none 0 .crippled
    queued.pending = some (0, 0) ∧ lost.pending = some (0, 0) ∧
      match lost.submit sourceLossPack sourceLossSubmit with
      | .error _ => False
      | .ok begun =>
        ((begun.fx? 0).bind (·.clock? 0)).any fun k =>
          (k.phase = .startup && k.action.any fun act => act.ability = 0) = true := by
  refine ⟨by decide, ?_⟩
  refine ⟨by decide, ?_⟩
  rfl

/-- A kill is credited only across sides. -/
theorem friendly_fall_credits_no_kill (s : FS) (killer fallenSide : Nat) (att : List Nat)
    (h : s.sideOf killer = fallenSide) : s.creditKill killer fallenSide att = s := by
  unfold FS.creditKill
  simp [h]

def assistWitnessFX : FX :=
  { known := [], clocks := [], band := 0, slot := 0, protecting := none,
    lastAttacker := none, attackers := [], dealt := 0, kills := 0, assists := 0,
    lastHit := false, vitalityStart := 1000, woundBy := [], partBy := [] }

def assistWitnessPack : FightPack :=
  { pk := referencePack, abilities := [], grants := [], sources := [], wait := 0,
    tideStep := 0, tideSurging := 0, tideBound := 0, upkeep := 1, opening := 0,
    floor := 2, doctrines := 0, decisive := [] }

def sameSideAssistWitness : FS :=
  { sourceLossReadyState with
    fs := [enterFighter referencePack (referenceActor 0 0 []),
      enterFighter referencePack (referenceActor 1 1 []),
      enterFighter referencePack (referenceActor 2 1 [])],
    xs := [assistWitnessFX,
      { assistWitnessFX with lastAttacker := some 0, attackers := [0, 2] }, assistWitnessFX] }

def sameKillerSideAssistControl : FS :=
  { sameSideAssistWitness with
    fs := [enterFighter referencePack (referenceActor 0 0 []),
      enterFighter referencePack (referenceActor 1 1 []),
      enterFighter referencePack (referenceActor 2 0 [])] }

def sameSideAssistOutcome : FS := sameSideAssistWitness.fDie assistWitnessPack 1

def killerSideAssistOutcome : FS := sameKillerSideAssistControl.fDie assistWitnessPack 1

/-- Current kill credit records every other attacker as an assist, including an attacker
on the fallen fighter's side, despite the opposing killer receiving the kill. -/
theorem same_side_helper_currently_receives_assist :
    sameSideAssistWitness.sideOf 0 ≠ sameSideAssistWitness.sideOf 1 ∧
    sameSideAssistWitness.sideOf 2 = sameSideAssistWitness.sideOf 1 ∧
    (sameSideAssistWitness.fx? 1).any
      (fun x => x.lastAttacker = some 0 && x.attackers = [0, 2]) = true ∧
    sameSideAssistOutcome.deaths = [(1, some 0)] ∧
    sameSideAssistOutcome.evs.head? = some (.died 1 0) ∧
    sameSideAssistOutcome.life 1 = .dead ∧
    (sameSideAssistOutcome.fx? 0).any (fun x => x.kills == 1 && x.lastHit) = true ∧
    (sameSideAssistOutcome.fx? 2).any (fun x => x.assists = 1) = true := by
  decide

/-- Positive control: a helper on the killer's side is also credited by the current rule. -/
theorem killer_side_helper_currently_receives_assist :
    sameKillerSideAssistControl.sideOf 2 = sameKillerSideAssistControl.sideOf 0 ∧
    (killerSideAssistOutcome.fx? 0).any
      (fun x => x.kills == 1 && x.lastHit) = true ∧
    (killerSideAssistOutcome.fx? 2).any
      (fun x => x.assists = 1) = true := by
  decide

/-! ### BTL-16: composed defeat and decision ordering -/

def decisiveFallPack : FightPack :=
  { pk := referencePack, abilities := [], grants := [], sources := [], wait := 0,
    tideStep := 25, tideSurging := 75, tideBound := 100, upkeep := 1, opening := 0,
    floor := 2, doctrines := 2, decisive := [1, 3] }

def decisiveFallClock : Clock :=
  { part := none, generation := 0, phase := .idle, readyAt := 0, action := none }

def decisiveFallFX (clocks : List Clock := []) : FX :=
  { known := [], clocks, band := 0, slot := 0, protecting := none,
    lastAttacker := none, attackers := [], dealt := 0, kills := 0, assists := 0,
    lastHit := false, vitalityStart := 1000, woundBy := [], partBy := [] }

def decisiveFallWitness : FS :=
  { sourceLossReadyState with
    fs := [enterFighter referencePack (referenceActor 0 0 []),
      enterFighter referencePack (referenceActor 1 1 []),
      enterFighter referencePack (referenceActor 2 1 []),
      enterFighter referencePack (referenceActor 3 1 [])],
    xs := [decisiveFallFX [decisiveFallClock], decisiveFallFX,
      decisiveFallFX [decisiveFallClock], decisiveFallFX [decisiveFallClock]],
    now := 10, tide := -75 }

def decisiveFallOutcome : FS := decisiveFallWitness.fDie decisiveFallPack 1

def decisiveFallAfterReady : FS :=
  FS.ready decisiveFallPack (FS.checkEnd decisiveFallPack decisiveFallOutcome) 2 0 0

def decisiveFallSummary : Summary :=
  { liveHeads := 0, workingHeads := 0, liveEyes := 0, workingEyes := 0, sight := false }

/-- The true fall records death, then exactly one decisive milestone and tide shift; a
living guard and the second decisive fighter remain, and the next ready decision sees the
updated tide. -/
theorem decisive_fall_orders_milestone_tide_before_next_decision :
    decisiveFallOutcome.evs =
      [.died 1 (-1), .anat (.anatomy 1 decisiveFallSummary),
       .bossDefeated 1 (-1) 1, .tide (-75) 75] ∧
    decisiveFallOutcome.deaths = [(1, none)] ∧
    decisiveFallOutcome.tide = 75 ∧
    decisiveFallOutcome.life 1 = .dead ∧
    decisiveFallOutcome.life 2 = .active ∧
    decisiveFallOutcome.life 3 = .active ∧
    decisiveFallAfterReady.pending = some (2, 0) ∧
    decisiveFallAfterReady.tide = 75 := by
  decide

def zeroStartFallState : FS :=
  { decisiveFallWitness with
    xs := [decisiveFallFX [decisiveFallClock],
      { decisiveFallFX with vitalityStart := 0 },
      decisiveFallFX [decisiveFallClock], decisiveFallFX [decisiveFallClock]] }

def zeroStartFallOutcome : FS := zeroStartFallState.fDie decisiveFallPack 1

/-- A decisive actor with no starting vitality still dies, but is not a boss defeat and
does not alter the tide. -/
theorem zero_vitality_start_is_not_decisive_defeat :
    zeroStartFallOutcome.life 1 = .dead ∧
    zeroStartFallOutcome.tide = zeroStartFallState.tide ∧
    zeroStartFallOutcome.evs =
      [.died 1 (-1), .anat (.anatomy 1 decisiveFallSummary)] := by
  decide

def nonDecisiveFallOutcome : FS :=
  decisiveFallWitness.fDie { decisiveFallPack with decisive := [3] } 1

/-- An ordinary death is not promoted to a decisive milestone or tide shift. -/
theorem nondecisive_death_has_no_boss_milestone :
    nonDecisiveFallOutcome.life 1 = .dead ∧
    nonDecisiveFallOutcome.tide = decisiveFallWitness.tide ∧
    nonDecisiveFallOutcome.evs =
      [.died 1 (-1), .anat (.anatomy 1 decisiveFallSummary)] := by
  decide

def phaseOnlyOutcome : FS :=
  decisiveFallWitness.recordPhase decisiveFallPack 3 1

/-- Entering a phase while its fighter is alive records a phase, not a defeat or tide move. -/
theorem phase_entry_alone_has_no_boss_milestone :
    phaseOnlyOutcome.life 3 = .active ∧
    phaseOnlyOutcome.tide = decisiveFallWitness.tide ∧
    phaseOnlyOutcome.phases.length = 1 ∧
    phaseOnlyOutcome.evs.head? = some (.phase 3 1) := by
  decide

def secondDecisiveFallOutcome : FS := decisiveFallOutcome.fDie decisiveFallPack 3

/-- A second decisive fighter remains eligible for its own single milestone and tide
step; the first fall did not end the field while its guard and opposing side survived. -/
theorem two_decisive_falls_emit_one_milestone_each :
    secondDecisiveFallOutcome.evs =
      [.died 1 (-1), .anat (.anatomy 1 decisiveFallSummary),
       .bossDefeated 1 (-1) 1, .tide (-75) 75,
       .died 3 (-1), .anat (.anatomy 3 decisiveFallSummary),
       .bossDefeated 3 (-1) 1, .tide 75 100] ∧
    secondDecisiveFallOutcome.deaths = [(1, none), (3, none)] ∧
    secondDecisiveFallOutcome.tide = 100 ∧
    secondDecisiveFallOutcome.life 2 = .active ∧
    secondDecisiveFallOutcome.life 3 = .dead := by
  decide

/-! ### BTL-18: settle before held-field conclusion -/

def heldFieldPack : FightPack := { decisiveFallPack with decisive := [] }

def heldFieldSettlement : FS :=
  { decisiveFallWitness with
    fs := [enterFighter referencePack (referenceActor 0 0 []),
      { enterFighter referencePack (referenceActor 1 1 []) with life := .downed },
      { enterFighter referencePack (referenceActor 2 1 []) with life := .downed }],
    xs := [decisiveFallFX [decisiveFallClock], decisiveFallFX, decisiveFallFX],
    queue := [], pending := none, work := [], over := false, deaths := [], evs := [] }

def heldFieldConclusionOutcome : FS :=
  FS.checkEnd heldFieldPack heldFieldSettlement

/-- The concrete held-field fixture reaches the modeled terminal branch; this does not bind
the Rust settle loop or prove its output actor/equipment invariants. -/
theorem held_field_fixture_sets_over_flag :
    heldFieldConclusionOutcome.over = true := by
  decide

def heldFieldControl : FS :=
  { heldFieldSettlement with
    fs := [enterFighter referencePack (referenceActor 0 0 []),
      enterFighter referencePack (referenceActor 1 1 []),
      enterFighter referencePack (referenceActor 2 1 [])],
    xs := [decisiveFallFX [decisiveFallClock], decisiveFallFX [decisiveFallClock],
      decisiveFallFX [decisiveFallClock]] }

def heldFieldControlOutcome : FS := FS.checkEnd heldFieldPack heldFieldControl

/-- A second active side is a positive control: held-field settlement must not end a fight
that still has two standing sides. -/
theorem two_standing_sides_keep_conclusion_open :
    heldFieldControl.standingSides heldFieldPack = [0, 1] ∧
    heldFieldControlOutcome.over = false := by
  decide

end Aincrad.Battle
