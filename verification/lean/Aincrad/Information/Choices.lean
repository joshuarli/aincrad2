import Aincrad.Information.BattlePolicy

/-!
The complete controller-facing legal-choice record for a battle decision. The model keeps
source identity, ordered target membership and visible anatomical detail together, so equality
means that every modeled part of the offer is unchanged. Its request is the already-permitted
input; conformance evidence is still needed to establish that production builds that input
without reading hidden battle state.
-/

namespace Aincrad.Information.Choices

inductive TargetMode where
  | selfOnly
  | enemy
  deriving DecidableEq, Repr

structure Source where
  ability : Nat
  sourceInstance : Nat
  generation : Nat
  clock : Nat
  part : Option Nat
  hands : Nat
  targetMode : TargetMode
  reach : Nat
  restrictedTag : Option Nat
  selfHealthBelow : Option Nat
  deriving DecidableEq, Repr

structure Choice where
  source : Source
  target : Option Nat
  targetParts : List Nat
  deriving DecidableEq, Repr

structure Request where
  selfId : Nat
  selfSide : Nat
  selfHealth : Nat
  sources : List Source
  targets : List Aincrad.Information.BattlePolicy.Perceived
  deriving DecidableEq, Repr

structure World where
  request : Request
  hiddenHealth : Nat
  hiddenParts : List Aincrad.Information.BattlePolicy.Part
  hiddenSources : List Source
  deriving DecidableEq, Repr

/-- Readiness may use the actor's own exact health, which the request carries. -/
def sourceReady (request : Request) (source : Source) : Bool :=
  match source.selfHealthBelow with
  | none => true
  | some limit => request.selfHealth < limit

def partPermitted (restrictedTag : Option Nat)
    (part : Aincrad.Information.BattlePolicy.Part) : Bool :=
  part.condition != .gone && !part.concealed &&
    match restrictedTag with
    | none => true
    | some tag => part.tags.contains tag

/-- Blind targets keep actor-level choices but supply no anatomical target detail. -/
def targetParts (restrictedTag : Option Nat)
    (seen : Aincrad.Information.BattlePolicy.Perceived) : List Nat :=
  if seen.visible then
    (seen.parts.getD []).filterMap fun part =>
      if partPermitted restrictedTag part then some part.id else none
  else []

def choicesFor (request : Request) (source : Source) : List Choice :=
  if !sourceReady request source then []
  else match source.targetMode with
    | .selfOnly => [{ source := source, target := none, targetParts := [] }]
    | .enemy => request.targets.filterMap fun seen =>
        if Aincrad.Information.BattlePolicy.canTarget request.selfSide source.reach
            source.restrictedTag seen then
          some {
            source := source,
            target := some seen.id,
            targetParts := targetParts source.restrictedTag seen
          }
        else none

/-- The output is a list on purpose: equality retains membership, order and every record field. -/
def legalOffer (request : Request) : List Choice :=
  request.sources.flatMap (choicesFor request)

def equivalent (left right : World) : Prop := left.request = right.request

def offerOf (world : World) : List Choice := legalOffer world.request

theorem full_offer_noninterference (left right : World)
    (samePermittedRequest : equivalent left right) : offerOf left = offerOf right := by
  unfold offerOf equivalent at *
  rw [samePermittedRequest]

theorem offer_count_noninterference (left right : World)
    (samePermittedRequest : equivalent left right) :
    (offerOf left).length = (offerOf right).length := by
  exact congrArg List.length (full_offer_noninterference left right samePermittedRequest)

def healthGatedSource : Source := {
  ability := 2,
  sourceInstance := 0,
  generation := 0,
  clock := 0,
  part := none,
  hands := 0,
  targetMode := .selfOnly,
  reach := 0,
  restrictedTag := none,
  selfHealthBelow := some 500
}

def healthRequest (selfHealth : Nat) : Request := {
  selfId := 0,
  selfSide := 0,
  selfHealth := selfHealth,
  sources := [healthGatedSource],
  targets := []
}

theorem authorized_self_health_can_change_offer :
    legalOffer (healthRequest 400) ≠ legalOffer (healthRequest 1000) := by
  decide

def hiddenSource : Source := {
  ability := 1,
  sourceInstance := 0,
  generation := 0,
  clock := 0,
  part := none,
  hands := 0,
  targetMode := .enemy,
  reach := 2,
  restrictedTag := none,
  selfHealthBelow := none
}

def blindTarget : Aincrad.Information.BattlePolicy.Perceived := {
  id := 1,
  side := 1,
  species := 0,
  threat := 0,
  visible := false,
  alive := none,
  healthBand := none,
  posture := none,
  band := none,
  distance := some 1,
  parts := none,
  sourceClock := none,
  telegraph := none
}

def hiddenHealthRequest : Request := {
  selfId := 0,
  selfSide := 0,
  selfHealth := 1000,
  sources := [hiddenSource],
  targets := [blindTarget]
}

def hiddenWorld (health : Nat) : World := {
  request := hiddenHealthRequest,
  hiddenHealth := health,
  hiddenParts := [],
  hiddenSources := []
}

/-- A weakened builder that reads actual target health even when the request hides it. -/
def hiddenHealthLeak (world : World) : List Choice :=
  if world.hiddenHealth < 500 then [] else legalOffer world.request

theorem hidden_health_leak_changes_offer :
    hiddenHealthLeak (hiddenWorld 1000) ≠ hiddenHealthLeak (hiddenWorld 400) := by
  decide

end Aincrad.Information.Choices
