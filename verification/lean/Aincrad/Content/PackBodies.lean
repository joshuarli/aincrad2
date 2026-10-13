import Aincrad.Content.WorldPackReader
import Aincrad.Content.BattlePackReader
import Aincrad.Content.Narration
import Aincrad.Content.Story
import Aincrad.Content.Codex
import Aincrad.Content.Telling

/-!
Read all six pack bodies in release decode order while carrying one bounded-decode
budget between readers. This returns decoded body projections only: world phase-four
reconstruction, battle runtime validation, cross-pack links, and story program building
remain outside this body-decoder contract.
-/

namespace Aincrad.Content.PackBodies

open Aincrad.Content

/-- The six body projections produced by one ordered read. -/
structure Views where
  world : WorldPackReader.View
  battle : BattlePackReader.View
  narration : Narration.View
  story : Story.View
  codex : Codex.View
  telling : Telling.View

/-- The remaining five projections after a successfully decoded World body. -/
structure RemainingViews where
  battle : BattlePackReader.View
  narration : Narration.View
  story : Story.View
  codex : Codex.View
  telling : Telling.View

/-- A successfully decoded World body that retains its source and exact budget.
The proof field ties the retained bytes, limits, initial state and decoded view together;
the retained view's budget is therefore the actual result used by later readers. A private
constructor alone is not this invariant: callers must be unable to supply an unrelated view.
-/
structure WorldStage where
  private mk ::
  private source : ByteArray
  private limits : Decode.Limits
  private initial : Decode.St
  private decoded : WorldPackReader.View
  private readerSucceeded : WorldPackReader.read source limits initial = .ok decoded

/-- Original complete World bytes retained for selected graph checks. -/
def WorldStage.sourceBytes (stage : WorldStage) : ByteArray := stage.source

/-- The complete World reader result, including its exact accumulated budget. -/
def WorldStage.view (stage : WorldStage) : WorldPackReader.View := stage.decoded

/-- The total budget after the final body, already retained by the telling view. -/
def Views.budget (views : Views) : Decode.St := views.telling.budget

private def worldError : WorldPackReader.ReadError → Err
  | .notAPack => .packDecode .world
  | .unsupportedFormat _ => .unsupportedPackFormat .world
  | .decode => .packDecode .world
  | .trailing _ => .trailingPackData .world
  | .embeddedFormat _ => .unsupportedPackFormat .world
  | .limit _ _ => .decodeLimitExceeded .world
  | .invalidBudget => .packDecode .world

private def battleError : BattlePackReader.ReadError → Err
  | .magic => .packDecode .battle
  | .format _ _ => .unsupportedPackFormat .battle
  | .decode => .packDecode .battle
  | .trailing _ => .trailingPackData .battle
  | .limit _ _ => .decodeLimitExceeded .battle
  | .invalidBudget => .packDecode .battle

private def narrationError : Narration.ReadError → Err
  | .unsupportedFormat _ => .unsupportedPackFormat .narration
  | .decode => .packDecode .narration
  | .trailing _ => .trailingPackData .narration
  | .limit _ _ => .decodeLimitExceeded .narration
  | .invalidBudget => .packDecode .narration

private def storyError : Story.ReadError → Err
  | .unsupportedFormat _ => .unsupportedPackFormat .story
  | .decode => .packDecode .story
  | .trailing _ => .trailingPackData .story
  | .limit _ _ => .decodeLimitExceeded .story
  | .invalidBudget => .packDecode .story

private def codexError : Codex.ReadError → Err
  | .unsupportedFormat _ => .unsupportedPackFormat .codex
  | .decode => .packDecode .codex
  | .trailing _ => .trailingPackData .codex
  | .limit _ _ => .decodeLimitExceeded .codex
  | .invalidBudget => .packDecode .codex

private def tellingError : Telling.ReadError → Err
  | .unsupportedFormat _ => .unsupportedPackFormat .telling
  | .decode => .packDecode .telling
  | .trailing _ => .trailingPackData .telling
  | .limit _ _ => .decodeLimitExceeded .telling
  | .invalidBudget => .packDecode .telling

/-- Decode the complete World wire body once and retain its source and resulting budget. -/
def readWorld (bytes : ByteArray) (limits : Decode.Limits) (initial : Decode.St) : Except Err WorldStage := do
  match h : WorldPackReader.read bytes limits initial with
  | .ok view => pure {
      source := bytes
      limits := limits
      initial := initial
      decoded := view
      readerSucceeded := h
    }
  | .error error => throw (worldError error)

/-- Read one Battle body using its native release-header precedence and normalized error. -/
def readBattle (bytes : ByteArray) (limits : Decode.Limits) (initial : Decode.St) : Except Err BattlePackReader.View := do
  if let some error := Pack.headerError .battle bytes then throw error
  match BattlePackReader.read bytes limits initial with
  | .ok view => pure view
  | .error error => throw (battleError error)

/-- A Battle body decode error keeps its role-specific release refusal after the
format-first wrapper has accepted the header. -/
theorem readBattle_decode_error (bytes : ByteArray) (limits : Decode.Limits) (initial : Decode.St)
    (headerAccepted : Pack.headerError .battle bytes = none)
    (decode : BattlePackReader.read bytes limits initial = .error .decode) :
    readBattle bytes limits initial = .error (.packDecode .battle) := by
  simp [readBattle, headerAccepted, decode, battleError] <;> rfl

/-- Read one Narration body using its native release-header precedence and normalized error. -/
def readNarration (bytes : ByteArray) (limits : Decode.Limits) (initial : Decode.St) : Except Err Narration.View := do
  if let some error := Pack.headerError .narration bytes then throw error
  match Narration.read bytes limits initial with
  | .ok view => pure view
  | .error error => throw (narrationError error)

/-- Read one Story body using its native release-header precedence and normalized error. -/
def readStory (bytes : ByteArray) (limits : Decode.Limits) (initial : Decode.St) : Except Err Story.View := do
  if let some error := Pack.headerError .story bytes then throw error
  match Story.read bytes limits initial with
  | .ok view => pure view
  | .error error => throw (storyError error)

/-- Read one Codex body using its native release-header precedence and normalized error. -/
def readCodex (bytes : ByteArray) (limits : Decode.Limits) (initial : Decode.St) : Except Err Codex.View := do
  if let some error := Pack.headerError .codex bytes then throw error
  match Codex.read bytes limits initial with
  | .ok view => pure view
  | .error error => throw (codexError error)

/-- Read one Telling body using its native release-header precedence and normalized error. -/
def readTelling (bytes : ByteArray) (limits : Decode.Limits) (initial : Decode.St) : Except Err Telling.View := do
  if let some error := Pack.headerError .telling bytes then throw error
  match Telling.read bytes limits initial with
  | .ok view => pure view
  | .error error => throw (tellingError error)

/-- Continue after the retained World stage in native order, carrying the stage's exact
budget through Battle, Narration, Story, Codex and Telling.
-/
def readRemaining (bytesOf : Role → ByteArray) (limits : Decode.Limits)
    (world : WorldStage) : Except Err RemainingViews := do
  let battle ← readBattle (bytesOf .battle) limits world.view.budget
  let narration ← readNarration (bytesOf .narration) limits battle.budget
  let story ← readStory (bytesOf .story) limits narration.budget
  let codex ← readCodex (bytesOf .codex) limits story.budget
  let telling ← readTelling (bytesOf .telling) limits codex.budget
  pure { battle, narration, story, codex, telling }

/-- Decode World, Battle, Narration, Story, Codex and Telling bodies in release order.
The world reader keeps its magic-first header order. The other five first run the
release format/header check, which is format-first. Each successful view passes its
exact budget to the next body. This does not construct runtime indexes or validate
relationships between decoded packs.
-/
def read (bytesOf : Role → ByteArray) (limits : Decode.Limits) (initial : Decode.St) : Except Err Views := do
  let world ← readWorld (bytesOf .world) limits initial
  let remaining ← readRemaining bytesOf limits world
  pure {
    world := world.view
    battle := remaining.battle
    narration := remaining.narration
    story := remaining.story
    codex := remaining.codex
    telling := remaining.telling
  }

end Aincrad.Content.PackBodies
