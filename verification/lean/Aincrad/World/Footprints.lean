import Aincrad.World.Algebra

/-!
Field-level footprints for the primitive effect algebra. A write set is derived from
the fields each operation updates; successful executions must preserve every field
outside that set. Indexed collections are treated as fields here; per-index balance
equations are outside this footprint layer.
-/

namespace Aincrad.World

inductive EffectField where
  | rules | nPlayers | nGroups | nItems | nLocations | nDwellings | nCommitments
  | time | nextEpisode | alive | wallet | place | weapon | armor | carried | member
  | memberPromise | episode | wakeGen | purse | roster | leader | store | address
  | dissolved | kind | owner | hearth | furnished | phase | obligations
  | moneyInitial | moneySources | moneySinks | bounties
  deriving DecidableEq, BEq, Repr

def World.sameField (before after : World) : EffectField → Prop
  | .rules => after.rules = before.rules
  | .nPlayers => after.nPlayers = before.nPlayers
  | .nGroups => after.nGroups = before.nGroups
  | .nItems => after.nItems = before.nItems
  | .nLocations => after.nLocations = before.nLocations
  | .nDwellings => after.nDwellings = before.nDwellings
  | .nCommitments => after.nCommitments = before.nCommitments
  | .time => after.time = before.time
  | .nextEpisode => after.nextEpisode = before.nextEpisode
  | .alive => after.alive = before.alive
  | .wallet => after.wallet = before.wallet
  | .place => after.place = before.place
  | .weapon => after.weapon = before.weapon
  | .armor => after.armor = before.armor
  | .carried => after.carried = before.carried
  | .member => after.member = before.member
  | .memberPromise => after.memberPromise = before.memberPromise
  | .episode => after.episode = before.episode
  | .wakeGen => after.wakeGen = before.wakeGen
  | .purse => after.purse = before.purse
  | .roster => after.roster = before.roster
  | .leader => after.leader = before.leader
  | .store => after.store = before.store
  | .address => after.address = before.address
  | .dissolved => after.dissolved = before.dissolved
  | .kind => after.kind = before.kind
  | .owner => after.owner = before.owner
  | .hearth => after.hearth = before.hearth
  | .furnished => after.furnished = before.furnished
  | .phase => after.phase = before.phase
  | .obligations => after.obligations = before.obligations
  | .moneyInitial => after.moneyInitial = before.moneyInitial
  | .moneySources => after.moneySources = before.moneySources
  | .moneySinks => after.moneySinks = before.moneySinks
  | .bounties => after.bounties = before.bounties

def Holder.field : Holder → EffectField
  | .wallet _ => .wallet
  | .purse _ => .purse
  | .hearth _ => .hearth
  | .bounty => .bounties

def Effect.writesField : Effect → EffectField → Bool
  | .mint holder _, f => decide (f = holder.field) || decide (f = .moneySources)
  | .sink holder _, f => decide (f = holder.field) || decide (f = .moneySinks)
  | .transfer source destination _, f =>
      decide (f = source.field) || decide (f = destination.field)
  | .createItem _ _, f => decide (f = .nItems) || decide (f = .kind)
      || decide (f = .owner) || decide (f = .carried)
  | .moveItem _ _ _, f =>
      decide (f = .owner) || decide (f = .carried) || decide (f = .weapon)
        || decide (f = .armor) || decide (f = .store) || decide (f = .furnished)
  | .equipWeapon _ _, f => decide (f = .weapon)
  | .equipArmor _ _ _, f => decide (f = .armor)
  | .beginEpisode _ _, f => decide (f = .episode) || decide (f = .nextEpisode)
      || decide (f = .wakeGen)
  | .settle _ _ _, f => decide (f = .phase) || decide (f = .obligations)
  | .join _ _ _, f =>
      decide (f = .roster) || decide (f = .member) || decide (f = .memberPromise)
        || decide (f = .obligations)
  | .leave _ _, f =>
      decide (f = .wallet) || decide (f = .purse) || decide (f = .member) || decide (f = .memberPromise)
        || decide (f = .obligations) || decide (f = .phase) || decide (f = .roster)
        || decide (f = .leader) || decide (f = .dissolved) || decide (f = .store)
        || decide (f = .owner)
  | .die _, f =>
      decide (f = .wallet) || decide (f = .purse) || decide (f = .alive) || decide (f = .episode) || decide (f = .member)
        || decide (f = .memberPromise) || decide (f = .obligations) || decide (f = .phase)
        || decide (f = .roster) || decide (f = .leader) || decide (f = .dissolved)
        || decide (f = .store) || decide (f = .owner)
  | .endProposal _ _, f => decide (f = .phase) || decide (f = .obligations)

def EffectFootprint (e : Effect) (before after : World) : Prop :=
  ∀ field, e.writesField field = false → World.sameField before after field

theorem sameField_refl (w : World) (field : EffectField) : World.sameField w w field := by
  cases field <;> rfl

theorem leaveBand_footprint (before after : World) (player : Nat) (death : Bool)
    (h : before.leaveBand player death = some after) :
    ∀ field, Effect.writesField (.leave player death) field = false →
      World.sameField before after field := by
  intro field hfield
  unfold World.leaveBand at h
  repeat' (first | split at h)
  all_goals try simp at h
  all_goals try cases h
  all_goals cases field <;> simp_all [Effect.writesField,
    World.sameField, World.releaseDuty]

theorem dissolveBand_footprint (before after : World) (player : Nat) (death : Bool)
    (h : before.dissolveBand player death = some after) :
    ∀ field, Effect.writesField (.leave player death) field = false →
      World.sameField before after field := by
  unfold World.dissolveBand at h
  cases hm : before.member player with
  | none => simp [hm] at h
  | some group =>
      cases hp : before.memberPromise player with
      | none => simp [hm, hp] at h
      | some commitment =>
          cases hk : before.dutyIndex commitment player group with
          | none => simp [hm, hp, hk] at h
          | some obligation =>
              by_cases hc : player < before.nPlayers ∧ group < before.nGroups
                  ∧ commitment < before.nCommitments ∧ before.roster group = [player]
                  ∧ before.address group < before.nLocations
              · simp [hm, hp, hk, hc] at h
                cases ht : before.transfer (.purse group) (.wallet player) (before.purse group) with
                | none => simp [ht] at h
                | some middle =>
                    have htransfer := ht
                    simp [World.transfer] at htransfer
                    rcases htransfer with ⟨_, rfl⟩
                    simp only [ht, Option.some.injEq] at h
                    subst after
                    intro field hfield
                    cases field <;> simp_all [Effect.writesField,
                      World.sameField, World.finishDissolve, World.releaseDuty,
                      World.transfer, World.set, World.get]
              · simp [hm, hp, hk, hc] at h

theorem leave_footprint (before after : World) (player : Nat) (death : Bool)
    (h : before.leave player death = some after) : EffectFootprint (.leave player death) before after := by
  intro field hfield
  cases hm : before.member player with
  | none => simp [World.leave, hm] at h
  | some group =>
      simp only [World.leave, hm] at h
      split at h
      · exact leaveBand_footprint before after player death h field hfield
      · exact dissolveBand_footprint before after player death h field hfield

theorem sameField_trans {first middle last : World} (field : EffectField)
    (h₁ : World.sameField first middle field) (h₂ : World.sameField middle last field) :
    World.sameField first last field := by
  cases field <;> simp_all [World.sameField]

theorem apply_footprint (before after : World) (e : Effect)
    (h : before.apply e = some after) : EffectFootprint e before after := by
  cases e with
  | mint holder amount =>
      intro field hfield
      simp only [World.apply] at h
      unfold World.mint at h
      split at h
      · injection h with h; subst after
        cases holder <;> cases field <;> simp_all [Effect.writesField, Holder.field,
          World.sameField, World.set, World.get]
      · simp at h
  | sink holder amount =>
      intro field hfield
      simp only [World.apply] at h
      unfold World.sink at h
      split at h
      · injection h with h; subst after
        cases holder <;> cases field <;> simp_all [Effect.writesField, Holder.field,
          World.sameField, World.set, World.get]
      · simp at h
  | transfer source destination amount =>
      intro field hfield
      simp only [World.apply] at h
      unfold World.transfer at h
      split at h
      · injection h with h; subst after
        cases source <;> cases destination <;> cases field <;>
          simp_all [Effect.writesField, Holder.field, World.sameField, World.set, World.get]
      · simp at h
  | createItem kind player =>
      intro field hfield
      simp only [World.apply] at h
      unfold World.createItem at h
      split at h
      · injection h with h; subst after
        cases field <;> simp_all [Effect.writesField, World.sameField]
      · simp at h
  | moveItem item destination actor =>
      intro field hfield
      simp only [World.apply] at h
      unfold World.moveItem at h
      split at h
      · injection h with h; subst after
        have hf := (detach_frame before item).trans (attach_frame (before.detach item) item destination actor)
        cases hf
        cases field <;> simp_all [Effect.writesField, World.sameField]
      · simp at h
  | equipWeapon player item =>
      intro field hfield
      simp only [World.apply] at h
      unfold World.equipWeapon at h
      split at h
      · injection h with h; subst after
        cases field <;> simp_all [Effect.writesField, World.sameField]
      · simp at h
  | equipArmor player slot item =>
      intro field hfield
      simp only [World.apply] at h
      unfold World.equipArmor at h
      split at h
      · injection h with h; subst after
        cases field <;> simp_all [Effect.writesField, World.sameField]
      · simp at h
  | beginEpisode player duration =>
      intro field hfield
      simp only [World.apply] at h
      unfold World.beginEpisode at h
      split at h
      · injection h with h; subst after
        cases field <;> simp_all [Effect.writesField, World.sameField]
      · simp at h
  | settle commitment obligation status =>
      intro field hfield
      simp only [World.apply] at h
      unfold World.settleObligation at h
      split at h
      · split at h
        · simp at h
        · split at h
          · injection h with h; subst after
            cases field <;> simp_all [Effect.writesField, World.sameField]
          · split at h
            · simp at h
            · injection h with h; subst after
              cases field <;> simp_all [Effect.writesField, World.sameField]
      · simp at h
  | join player group commitment =>
      intro field hfield
      simp only [World.apply] at h
      unfold World.joinBand at h
      split at h
      · injection h with h; subst after
        cases field <;> simp_all [Effect.writesField, World.sameField]
      · simp at h
  | leave player death =>
      intro field hfield
      simp only [World.apply] at h
      exact leave_footprint before after player death h field hfield
  | die player =>
      intro field hfield
      simp only [World.apply] at h
      unfold World.die at h
      split at h
      · cases hm : before.member player with
        | none =>
            simp [hm, World.markDead] at h
            subst after
            cases field <;> simp_all [Effect.writesField,
              World.sameField]
        | some group =>
            simp only [hm] at h
            cases hl : before.leave player true with
            | none => simp [hl] at h
            | some middle =>
                simp only [hl, Option.map_some, Option.some.injEq] at h
                subst after
                have hleave := leave_footprint before middle player true hl
                have hfieldLeave : Effect.writesField (.leave player true) field = false := by
                  cases field <;> simp_all [Effect.writesField]
                have hmiddle := hleave field hfieldLeave
                cases field <;> simp_all [Effect.writesField,
                  World.sameField, World.markDead]
      · simp at h
  | endProposal commitment phase =>
      intro field hfield
      simp only [World.apply] at h
      unfold World.endProposal at h
      split at h
      · injection h with h; subst after
        cases field <;> simp_all [Effect.writesField, World.sameField]
      · simp at h

end Aincrad.World
