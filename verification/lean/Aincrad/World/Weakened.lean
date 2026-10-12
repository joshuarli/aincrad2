import Aincrad.World.Witnesses

/-!
Deliberately weakened models, each shown false by a counterexample. None of these
theorems is registered: they exist to show that the registered statements are not
vacuous, because dropping any one guard breaks the invariant it protects.
-/

namespace Aincrad.World

/-- A credit with no matching debit and no mint record: value appears from nowhere. -/
def weakCredit (w : World) (p n : Nat) : World :=
  w.set (.wallet p) (w.wallet p + n)

theorem weakCredit_breaks_money :
    MoneyOk witnessSpec.build ∧ ¬ MoneyOk (weakCredit witnessSpec.build 1 5) := by
  decide

/-- A move that enters the new container and leaves the old one listing the item: the
item has two locations. -/
def weakMove (w : World) (i p : Nat) : World :=
  { w with carried := upd w.carried p (insertAsc i (w.carried p)), owner := upd w.owner i (.player p) }

theorem weakMove_breaks_ownership :
    ItemsOk witnessSpec.build ∧ ¬ ItemsOk (weakMove witnessSpec.build 0 2) := by
  decide

/-- A transfer that debits and then fails to credit, leaving the debit committed. -/
def weakPartialTransfer (w : World) (a : Nat) (n : Nat) : World :=
  w.set (.wallet a) (w.wallet a - n)

theorem weakPartialTransfer_breaks_money :
    ¬ MoneyOk (weakPartialTransfer witnessSpec.build 0 4) := by
  decide

/-- An episode started without the aliveness guard. -/
def weakBegin (w : World) (p d : Nat) : World :=
  { w with
    episode := upd w.episode p (some (w.nextEpisode, w.time + d))
    nextEpisode := w.nextEpisode + 1 }

theorem weakBegin_breaks_episodes :
    EpisodesOkB witnessSpec.build ∧
    (witnessSpec.build.die 2).map (fun w => decide (EpisodesOkB (weakBegin w 2 5))) = some false := by
  decide

/-- A settlement that may overwrite a terminal outcome. -/
def weakSettle (_s t : Status) : Status := t

/-- With the guard removed a met obligation can be voided afterwards: two terminal
outcomes for one obligation, which `settle_once` forbids. -/
theorem weakSettle_allows_two_outcomes :
    weakSettle (weakSettle .pending .met) .void ≠ weakSettle .pending .met := by
  decide

/-- The receipts of the weak rule: two terminal receipts for one obligation. -/
def weakReceipts : Status → List Status → Nat
  | _, [] => 0
  | _, _ :: ts => 1 + weakReceipts .pending ts

theorem weakReceipts_exceeds_one : weakReceipts .pending [.met, .void] = 2 := by decide

end Aincrad.World
