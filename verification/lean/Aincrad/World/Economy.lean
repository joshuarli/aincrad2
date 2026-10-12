import Aincrad.World.Ownership

/-!
Money accounting (WLD-03): `initial + minted = holdings + sinks`, over every holder
the engine's accounting audit found: player wallets, band purses, the money lots of
dwellings, and uncollected bounties. A transfer moves value between holders and
changes no counter; a mint is the only way value enters and a sink the only way it
leaves, each recorded once in its counter.
-/

namespace Aincrad.World

/-- The holders of money. -/
inductive Holder where
  | wallet (p : Nat)
  | purse (g : Nat)
  | hearth (d : Nat)
  | bounty
  deriving DecidableEq, Repr

def World.holdings (w : World) : Nat :=
  sumTo w.nPlayers w.wallet + sumTo w.nGroups w.purse + sumTo w.nDwellings w.hearth + w.bounties

/-- Largest value one wallet or purse can hold (an unsigned 32-bit amount). -/
def purseLimit : Nat := 4294967295

def Holder.inRange (w : World) : Holder → Prop
  | .wallet p => p < w.nPlayers
  | .purse g => g < w.nGroups ∧ w.dissolved g = false
  | .hearth d => d < w.nDwellings
  | .bounty => True

instance (w : World) (h : Holder) : Decidable (h.inRange w) := by
  cases h <;> simp only [Holder.inRange] <;> infer_instance

def World.get (w : World) : Holder → Nat
  | .wallet p => w.wallet p
  | .purse g => w.purse g
  | .hearth d => w.hearth d
  | .bounty => w.bounties

def World.set (w : World) : Holder → Nat → World
  | .wallet p, v => { w with wallet := upd w.wallet p v }
  | .purse g, v => { w with purse := upd w.purse g v }
  | .hearth d, v => { w with hearth := upd w.hearth d v }
  | .bounty, v => { w with bounties := v }

/-- The largest value the holder may take. -/
def Holder.limit : Holder → Nat
  | .wallet _ => purseLimit
  | .purse _ => purseLimit
  | .hearth _ => purseLimit
  | .bounty => 18446744073709551615

/-- Every holder in range holds at most what it can represent. -/
def WithinLimits (w : World) : Prop := ∀ h : Holder, h.inRange w → w.get h ≤ h.limit

/-- The identity itself. -/
def MoneyOk (w : World) : Prop := w.moneyInitial + w.moneySources = w.holdings + w.moneySinks

theorem holdings_set (w : World) (h : Holder) (v : Nat) (hr : h.inRange w) :
    (w.set h v).holdings + w.get h = w.holdings + v := by
  cases h with
  | wallet p =>
    have := sumTo_upd w.nPlayers w.wallet p v hr
    simp only [World.holdings, World.set, World.get]
    omega
  | purse g =>
    have := sumTo_upd w.nGroups w.purse g v hr.1
    simp only [World.holdings, World.set, World.get]
    omega
  | hearth d =>
    have := sumTo_upd w.nDwellings w.hearth d v hr
    simp only [World.holdings, World.set, World.get]
    omega
  | bounty =>
    simp only [World.holdings, World.set, World.get]
    omega

theorem set_frame (w : World) (h : Holder) (v : Nat) :
    (w.set h v).moneyInitial = w.moneyInitial ∧ (w.set h v).moneySources = w.moneySources
    ∧ (w.set h v).moneySinks = w.moneySinks ∧ (w.set h v).nPlayers = w.nPlayers
    ∧ (w.set h v).nGroups = w.nGroups ∧ (w.set h v).nDwellings = w.nDwellings
    ∧ (w.set h v).owner = w.owner ∧ (w.set h v).carried = w.carried
    ∧ (w.set h v).store = w.store ∧ (w.set h v).furnished = w.furnished
    ∧ (w.set h v).nItems = w.nItems ∧ (w.set h v).rules = w.rules
    ∧ (w.set h v).weapon = w.weapon ∧ (w.set h v).armor = w.armor
    ∧ (w.set h v).kind = w.kind ∧ (w.set h v).alive = w.alive
    ∧ (w.set h v).nLocations = w.nLocations := by
  cases h <;> exact ⟨rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl⟩

theorem set_alive (w : World) (h : Holder) (v : Nat) : (w.set h v).alive = w.alive := by
  cases h <;> rfl

/-- A new unit of money enters the world at a holder: the one primitive that
raises the minted counter. A holder that would overflow refuses. -/
def World.mint (w : World) (h : Holder) (n : Nat) : Option World :=
  if h.inRange w ∧ w.get h + n ≤ h.limit then
    some { w.set h (w.get h + n) with moneySources := w.moneySources + n }
  else none

/-- Money leaves the world from a holder: the one primitive that raises the sink
counter. A holder that cannot cover it refuses. -/
def World.sink (w : World) (h : Holder) (n : Nat) : Option World :=
  if h.inRange w ∧ n ≤ w.get h then
    some { w.set h (w.get h - n) with moneySinks := w.moneySinks + n }
  else none

/-- A transfer debits one holder and credits another in one step, or does nothing:
no counter changes. -/
def World.transfer (w : World) (a b : Holder) (n : Nat) : Option World :=
  if a.inRange w ∧ b.inRange w ∧ n ≤ w.get a ∧ ((w.set a (w.get a - n)).get b + n ≤ b.limit) then
    let w1 := w.set a (w.get a - n)
    some (w1.set b (w1.get b + n))
  else none

theorem holdings_with_sources (x : World) (s : Nat) :
    ({ x with moneySources := s } : World).holdings = x.holdings := rfl

theorem holdings_with_sinks (x : World) (s : Nat) :
    ({ x with moneySinks := s } : World).holdings = x.holdings := rfl

theorem mint_moneyOk (w w' : World) (h : Holder) (n : Nat) (hv : MoneyOk w)
    (hm : w.mint h n = some w') : MoneyOk w' := by
  unfold World.mint at hm
  split at hm
  · rename_i g
    injection hm with hm
    subst hm
    have := holdings_set w h (w.get h + n) g.1
    obtain ⟨f1, f2, f3, _⟩ := set_frame w h (w.get h + n)
    unfold MoneyOk at hv
    show (w.set h (w.get h + n)).moneyInitial + (w.moneySources + n)
      = (w.set h (w.get h + n)).holdings + (w.set h (w.get h + n)).moneySinks
    rw [f1, f3]
    omega
  · simp at hm

theorem sink_moneyOk (w w' : World) (h : Holder) (n : Nat) (hv : MoneyOk w)
    (hm : w.sink h n = some w') : MoneyOk w' := by
  unfold World.sink at hm
  split at hm
  · rename_i g
    injection hm with hm
    subst hm
    have := holdings_set w h (w.get h - n) g.1
    obtain ⟨f1, f2, f3, _⟩ := set_frame w h (w.get h - n)
    unfold MoneyOk at hv
    show (w.set h (w.get h - n)).moneyInitial + (w.set h (w.get h - n)).moneySources
      = (w.set h (w.get h - n)).holdings + (w.moneySinks + n)
    rw [f1, f2]
    omega
  · simp at hm

theorem transfer_conserves (w w' : World) (a b : Holder) (n : Nat) (hv : MoneyOk w)
    (hm : w.transfer a b n = some w') :
    MoneyOk w' ∧ w'.holdings = w.holdings ∧ w'.moneyInitial = w.moneyInitial
      ∧ w'.moneySources = w.moneySources ∧ w'.moneySinks = w.moneySinks := by
  unfold World.transfer at hm
  split at hm
  · rename_i g
    obtain ⟨ha, hb, hn, hlim⟩ := g
    injection hm with hm
    subst hm
    have h1 := holdings_set w a (w.get a - n) ha
    have hb' : b.inRange (w.set a (w.get a - n)) := by
      cases b <;> simp only [Holder.inRange, World.set] at hb ⊢ <;> cases a <;> simpa [World.set] using hb
    have h2 := holdings_set (w.set a (w.get a - n)) b ((w.set a (w.get a - n)).get b + n) hb'
    obtain ⟨f1, f2, f3, _⟩ := set_frame w a (w.get a - n)
    obtain ⟨g1, g2, g3, _⟩ := set_frame (w.set a (w.get a - n)) b ((w.set a (w.get a - n)).get b + n)
    refine ⟨?_, ?_, ?_, ?_, ?_⟩
    · unfold MoneyOk at *
      simp only [g1, g2, g3, f1, f2, f3]
      omega
    · omega
    · simp only [g1, f1]
    · simp only [g2, f2]
    · simp only [g3, f3]
  · simp at hm

end Aincrad.World
