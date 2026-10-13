import Aincrad.Durability.ConnectedEffects

namespace Aincrad.Durability.Connected

theorem numbered_position (realm : Realm) (position : Nat) (origins : List Origin) (e : Event)
    (h : e ∈ numbered realm position origins) : e.id.position = position := by
  obtain ⟨i,rfl⟩ := List.mem_ofFn.mp h
  rfl

theorem reachable_event_ids_unique (s : Store) (reachable : Reachable s) :
    ((outbox s).map (·.id)).Nodup := by
  have positions : (s.journal.map (·.position)).Nodup := by
    rw [reachable_contiguous s reachable]
    exact List.nodup_range'
  unfold outbox
  rw [List.map_flatMap]
  apply List.pairwise_flatMap.mpr
  refine ⟨fun r _ => numbered_ids_unique s.realm r.position r.result.emissions,?_⟩
  have pairs := List.pairwise_map.mp positions
  apply pairs.imp
  intro r1 r2 different x hx y hy same
  obtain ⟨event1,mem1,rfl⟩ := List.mem_map.mp hx
  obtain ⟨event2,mem2,rfl⟩ := List.mem_map.mp hy
  have equal := congrArg EventId.position same
  rw [numbered_position s.realm r1.position r1.result.emissions event1 mem1,
      numbered_position s.realm r2.position r2.result.emissions event2 mem2] at equal
  exact different equal

theorem recovery_retains_unique_ids (image : RecoveryImage) (s : Store)
    (reachable : Reachable image.stored) (recovered : recover image = some s) :
    ((outbox s).map (·.id)).Nodup := by
  rw [(recovery_retains_history image s recovered).1]
  exact reachable_event_ids_unique image.stored reachable

theorem projection_current_authority (s : Store) (p : Principal) (e : Event)
    (allowed : readProjection s p e = true) :
    ∃ actor grant, e.origin = .projection actor grant ∧
      (s.tables.grants actor).active = true ∧
      (s.tables.grants actor).principal = p ∧
      (s.tables.grants actor).generation = grant.generation := by
  cases origin : e.origin with
  | receipt k before after => simp [readProjection,origin] at allowed
  | projection actor grant =>
    simp only [readProjection,origin,authorized,Bool.and_eq_true,beq_iff_eq] at allowed
    exact ⟨actor,grant,rfl,allowed.2.1.1,allowed.2.1.2,allowed.2.2⟩

structure Gateway where
  store : Store
  delivered : List EventId

def acknowledge (g : Gateway) (principal : Principal) (event : Event) : Option Gateway :=
  if event ∈ outbox g.store ∧ event.origin.recipient = principal then
    some { g with delivered := g.delivered ++ [event.id] }
  else none

def pending (g : Gateway) (principal : Principal) : List Event :=
  (outbox g.store).filter fun e => e.origin.recipient == principal && !(g.delivered.contains e.id)

def cursor (g : Gateway) (p : Principal) (position ordinal : Nat) : List Event :=
  publish g.store p position ordinal

theorem acknowledgement_preserves_cursor (g next : Gateway) (p : Principal) (e : Event)
    (ack : acknowledge g p e = some next) (reader : Principal) (position ordinal : Nat) :
    cursor next reader position ordinal = cursor g reader position ordinal := by
  unfold acknowledge at ack
  split at ack
  · cases ack; rfl
  · contradiction

theorem recovered_publication_origin (image : RecoveryImage) (s : Store)
    (reachable : Reachable image.stored) (recovered : recover image = some s)
    (p : Principal) (pos ord : Nat) (e : Event) (member : e ∈ publish s p pos ord) :
    CommittedOrigin s e := by
  have same := (recovery_retains_history image s recovered).1
  subst s
  exact publication_has_commit_origin image.stored reachable p pos ord e member

end Aincrad.Durability.Connected
