/-!
The world-state model: the state that carries each registered invariant, written
independently of the engine's own validation. Every collection is a total function
over a dense index range with an explicit population count, so a state is small and
the sums and updates the invariants speak of are plain recursion.

Item locations follow the reference profile's sum: an item is owned by a group, a
player, a place, a dwelling, or is destroyed; equipment is a field of the player, not
a further location. Historical owners are not state here: they are not a location.
-/

namespace Aincrad.World

/-- Where one unique item is. Equipment is `Player.weapon`/`Player.armor`, not a
sixth variant. -/
inductive ItemOwner where
  | group (g : Nat)
  | player (p : Nat)
  | location (l : Nat)
  | destroyed
  | dwelling (d : Nat)
  deriving DecidableEq, Repr

/-- The status of one obligation of a commitment. Distinct terminal outcomes stay
distinct; only `pending` is not terminal. -/
inductive Status where
  | pending
  | met
  | broken (reason : Nat)
  | withdrawn
  | void
  deriving DecidableEq, Repr

/-- What an obligation is owed for. Membership names the band it binds the holder to. -/
inductive Duty where
  | membership (g : Nat)
  | other
  deriving DecidableEq, Repr

structure Obligation where
  who : Nat
  duty : Duty
  status : Status
  deriving DecidableEq, Repr

/-- Where a commitment stands. `proposed` is offered and unanswered; `open_` is
accepted and live; `refused` (declined), `expired` and `closed` are terminal. -/
inductive Phase where
  | proposed
  | refused
  | expired
  | open_
  | closed
  deriving DecidableEq, Repr

def Phase.isTerminal : Phase → Bool
  | .refused | .expired | .closed => true
  | _ => false

/-- Content-derived constants the rules read. They are bound to the pack by the
driver's parameters; the model never invents them. -/
structure Rules where
  /-- Most members of one band. -/
  capacity : Nat
  /-- Most unique items one person carries. -/
  maxCarried : Nat
  /-- Most acts in one turn. -/
  maxActs : Nat
  /-- Most lots a band store holds. -/
  maxStore : Nat
  /-- Armor slots; a worn piece names its slot through `armorSlot`. -/
  slots : Nat
  /-- The item kind is a weapon. -/
  isWeapon : Nat → Bool
  /-- `some s` when the kind is armor for slot `s`. -/
  armorSlot : Nat → Option Nat
  /-- Shortest and longest wait, and the longest episode of any kind. -/
  waitMin : Nat
  waitMax : Nat
  episodeCap : Nat

/-- A band store lot of one unique item: who put it there and which item. -/
structure Lot where
  by_ : Nat
  item : Nat
  deriving DecidableEq, Repr

structure World where
  rules : Rules
  nPlayers : Nat
  nGroups : Nat
  nItems : Nat
  nLocations : Nat
  nDwellings : Nat
  nCommitments : Nat
  /-- Clock, in minutes. -/
  time : Nat
  nextEpisode : Nat
  -- players
  alive : Nat → Bool
  wallet : Nat → Nat
  place : Nat → Nat
  weapon : Nat → Option Nat
  armor : Nat → Nat → Option Nat
  carried : Nat → List Nat
  member : Nat → Option Nat
  memberPromise : Nat → Option Nat
  /-- The episode a player is in, and when it ends. -/
  episode : Nat → Option (Nat × Nat)
  wakeGen : Nat → Nat
  -- bands
  purse : Nat → Nat
  roster : Nat → List Nat
  leader : Nat → Option Nat
  store : Nat → List Lot
  address : Nat → Nat
  dissolved : Nat → Bool
  -- items
  kind : Nat → Nat
  owner : Nat → ItemOwner
  -- dwellings
  hearth : Nat → Nat
  furnished : Nat → List Nat
  -- commitments
  phase : Nat → Phase
  obligations : Nat → List Obligation
  -- money counters
  moneyInitial : Nat
  moneySources : Nat
  moneySinks : Nat
  /-- Col held in uncollected bounties. -/
  bounties : Nat

/-- Point update of a total function. -/
def upd {α : Type} (f : Nat → α) (i : Nat) (v : α) : Nat → α :=
  fun j => if j = i then v else f j

@[simp] theorem upd_same {α : Type} (f : Nat → α) (i : Nat) (v : α) : upd f i v i = v := by
  simp [upd]

theorem upd_other {α : Type} (f : Nat → α) (i j : Nat) (v : α) (h : j ≠ i) :
    upd f i v j = f j := by
  simp [upd, h]

/-- `f 0 + ... + f (n-1)`. -/
def sumTo (n : Nat) (f : Nat → Nat) : Nat :=
  match n with
  | 0 => 0
  | n + 1 => sumTo n f + f n

theorem sumTo_upd_below (f : Nat → Nat) (i v : Nat) :
    ∀ n, n ≤ i → sumTo n (upd f i v) = sumTo n f := by
  intro n
  induction n with
  | zero => intro _; rfl
  | succ n ih =>
    intro h
    simp only [sumTo]
    rw [ih (by omega), upd_other f i n v (by omega)]

theorem sumTo_upd (n : Nat) (f : Nat → Nat) (i v : Nat) (h : i < n) :
    sumTo n (upd f i v) + f i = sumTo n f + v := by
  induction n with
  | zero => omega
  | succ n ih =>
    simp only [sumTo]
    by_cases hi : i = n
    · subst hi
      rw [sumTo_upd_below f i v i (Nat.le_refl i)]
      simp; omega
    · have := ih (by omega)
      rw [upd_other f i n v (by omega)]
      omega

theorem sumTo_congr (n : Nat) (f g : Nat → Nat) (h : ∀ i, i < n → f i = g i) :
    sumTo n f = sumTo n g := by
  induction n with
  | zero => rfl
  | succ n ih =>
    simp only [sumTo]
    rw [ih (fun i hi => h i (by omega)), h n (by omega)]

/-- Insert into a strictly ascending list, keeping it strictly ascending. -/
def insertAsc (x : Nat) : List Nat → List Nat
  | [] => [x]
  | y :: ys => if x < y then x :: y :: ys else if x = y then y :: ys else y :: insertAsc x ys

/-- Insertion sort, structurally recursive so that small worlds reduce in the kernel;
equal elements keep their order. -/
def insSort : List Nat → List Nat
  | [] => []
  | x :: xs =>
    let rec ins (x : Nat) : List Nat → List Nat
      | [] => [x]
      | y :: ys => if x ≤ y then x :: y :: ys else y :: ins x ys
    ins x (insSort xs)

end Aincrad.World
