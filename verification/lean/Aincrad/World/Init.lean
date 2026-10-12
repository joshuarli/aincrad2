import Aincrad.World.Check

/-!
Initialization (WLD-01). A small-world specification states people, wallets, the
arrival kit and bands; `Spec.build` is the one world it describes and `init` accepts it
only when every named invariant holds. An invalid inventory is rejected, never
repaired: whatever `init` returns is exactly `Spec.build`.
-/

namespace Aincrad.World

structure PlayerSpec where
  alive : Bool
  wallet : Nat
  weapon : Option Nat

/-- An arrival item: its kind, its class (`isWeapon`/armor slot come from `rules`) and
the person who holds it. -/
structure ItemSpec where
  kind : Nat
  owner : Nat

structure BandSpec where
  leader : Nat
  members : List Nat
  purse : Nat

structure Spec where
  rules : Rules
  nLocations : Nat
  nDwellings : Nat
  start : Nat
  players : List PlayerSpec
  items : List ItemSpec
  bands : List BandSpec

/-- Everyone's money at the start: wallets and purses. -/
def Spec.initialMoney (s : Spec) : Nat :=
  (s.players.map (·.wallet)).foldl (· + ·) 0 + (s.bands.map (·.purse)).foldl (· + ·) 0

/-- The world a specification describes, exactly as stated. -/
def Spec.build (s : Spec) : World :=
  let pa := s.players.toArray
  let ia := s.items.toArray
  let ba := s.bands.toArray
  let dP : PlayerSpec := ⟨true, 0, none⟩
  let dI : ItemSpec := ⟨0, 0⟩
  let dB : BandSpec := ⟨0, [], 0⟩
  let ownedBy := fun p => (List.range ia.size).filter fun i => (ia.getD i dI).owner == p
  let bandOf := fun p => ((List.range ba.size).filter fun g => p ∈ (ba.getD g dB).members).getLast?
  { rules := s.rules
    nPlayers := s.players.length, nGroups := s.bands.length, nItems := s.items.length
    nLocations := s.nLocations, nDwellings := s.nDwellings, nCommitments := s.bands.length
    time := 0, nextEpisode := 0
    alive := fun p => (pa.getD p dP).alive
    wallet := fun p => (pa.getD p dP).wallet
    place := fun _ => s.start
    weapon := fun p => (pa.getD p dP).weapon
    armor := fun _ _ => none
    carried := ownedBy
    member := bandOf
    memberPromise := bandOf
    episode := fun _ => none
    wakeGen := fun _ => 0
    purse := fun g => (ba.getD g dB).purse
    roster := fun g => (insSort (ba.getD g dB).members)
    leader := fun g => if g < ba.size then some (ba.getD g dB).leader else none
    store := fun _ => []
    address := fun _ => s.start
    dissolved := fun _ => false
    kind := fun i => (ia.getD i dI).kind
    owner := fun i => .player (ia.getD i dI).owner
    hearth := fun _ => 0
    furnished := fun _ => []
    phase := fun _ => .open_
    obligations := fun g => (insSort (ba.getD g dB).members).map fun p =>
      ⟨p, .membership g, .pending⟩
    moneyInitial := s.initialMoney, moneySources := 0, moneySinks := 0, bounties := 0 }

/-- Initialization: the described world when it satisfies every invariant, nothing
otherwise. -/
def Spec.init (s : Spec) : Option World :=
  if h : ValidB s.build then some s.build else none

/-- Initialization establishes every registered invariant. -/
theorem init_valid (s : Spec) (w : World) (h : s.init = some w) : Valid w := by
  unfold Spec.init at h
  split at h
  · rename_i hv
    injection h with h; subst h
    exact (valid_iff _).mpr hv
  · simp at h

/-- Nothing is repaired: an accepted specification yields exactly the world it states. -/
theorem init_exact (s : Spec) (w : World) (h : s.init = some w) : w = s.build := by
  unfold Spec.init at h
  split at h
  · injection h with h; exact h.symm
  · simp at h

/-- An invalid inventory is rejected. -/
theorem init_rejects (s : Spec) (h : ¬ Valid s.build) : s.init = none := by
  unfold Spec.init
  split
  · rename_i hv; exact absurd ((valid_iff _).mpr hv) h
  · rfl

end Aincrad.World
