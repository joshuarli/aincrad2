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

/-- Decode World, Battle, Narration, Story, Codex and Telling bodies in release order.
The world reader keeps its magic-first header order. The other five first run the
release format/header check, which is format-first. Each successful view passes its
exact budget to the next body. This does not construct runtime indexes or validate
relationships between decoded packs.
-/
def read (bytesOf : Role → ByteArray) (limits : Decode.Limits) (initial : Decode.St) : Except Err Views := do
  let worldBytes := bytesOf .world
  let world ← match WorldPackReader.read worldBytes limits initial with
    | .ok view => pure view
    | .error error => throw (worldError error)

  let battleBytes := bytesOf .battle
  if let some error := Pack.headerError .battle battleBytes then throw error
  let battle ← match BattlePackReader.read battleBytes limits world.budget with
    | .ok view => pure view
    | .error error => throw (battleError error)

  let narrationBytes := bytesOf .narration
  if let some error := Pack.headerError .narration narrationBytes then throw error
  let narration ← match Narration.read narrationBytes limits battle.budget with
    | .ok view => pure view
    | .error error => throw (narrationError error)

  let storyBytes := bytesOf .story
  if let some error := Pack.headerError .story storyBytes then throw error
  let story ← match Story.read storyBytes limits narration.budget with
    | .ok view => pure view
    | .error error => throw (storyError error)

  let codexBytes := bytesOf .codex
  if let some error := Pack.headerError .codex codexBytes then throw error
  let codex ← match Codex.read codexBytes limits story.budget with
    | .ok view => pure view
    | .error error => throw (codexError error)

  let tellingBytes := bytesOf .telling
  if let some error := Pack.headerError .telling tellingBytes then throw error
  let telling ← match Telling.read tellingBytes limits codex.budget with
    | .ok view => pure view
    | .error error => throw (tellingError error)

  pure { world, battle, narration, story, codex, telling }

end Aincrad.Content.PackBodies
