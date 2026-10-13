import Aincrad.Content.Battle
import Aincrad.Content.Release

namespace Aincrad.Content.ShowcaseEvidence

open Aincrad.Content

private def releaseId : String :=
  "0e0167ad70ef5fb5e8fecff976e63f885492defd8297060e6ac0873517880d7b"

private def manifestDigest : String :=
  "d6e94c6e7fa05baa90f003f75391b67c6eab8c58c2f04b5ffe7d53649b6e604b"

private def engineIdentity : String :=
  "eae9632c81c45bfb9699e9f7d7cae34def8bb1dc5c7f978a4b50ff15c6319648"

private def battleDigest : String :=
  "9fc11a50d24f0b5e4162199ad11aa34c408e19cebc72edd154cdf6b4b2e0be18"

private def check (root : String) : IO Unit := do
  let manifestBytes ← IO.FS.readBinFile (root ++ "/release.json")
  let worldBytes ← IO.FS.readBinFile (root ++ "/content.pack")
  let battleBytes ← IO.FS.readBinFile (root ++ "/battle.pack")
  let manifest ← match parseManifest manifestBytes with
    | .ok value => pure value
    | .error err => throw <| IO.userError s!"manifest refused: {reprStr err}"
  unless manifest.id == releaseId do
    throw <| IO.userError "release identity differs from the retained subject"
  unless hex manifestBytes == manifestDigest do
    throw <| IO.userError "manifest bytes differ from the retained subject"
  unless manifest.engine.semantics == engineIdentity do
    throw <| IO.userError "engine identity differs from the retained subject"
  let entry ← match manifest.entries.find? (·.role == Role.battle) with
    | some value => pure value
    | none => throw <| IO.userError "release has no battle entry"
  let worldEntry ← match manifest.entries.find? (·.role == Role.world) with
    | some value => pure value
    | none => throw <| IO.userError "release has no world entry"
  unless toString worldBytes.size == worldEntry.length do
    throw <| IO.userError "world payload length differs from the manifest"
  unless hex worldBytes == worldEntry.digest do
    throw <| IO.userError "retained world bytes do not match the manifest BLAKE3"
  unless entry.length == "187146" && entry.digest == battleDigest do
    throw <| IO.userError "manifest battle entry differs from the retained subject"
  unless toString battleBytes.size == entry.length do
    throw <| IO.userError "battle payload length differs from the manifest"
  unless hex battleBytes == entry.digest do
    throw <| IO.userError "retained battle bytes do not match the manifest BLAKE3"
  let some view := Battle.read battleBytes (Pack.headerLen Role.battle) |
    throw <| IO.userError "independent battle reader rejected the retained bytes"
  unless view.bodies[18]? == some Battle.showcasePlanInstance do
    throw <| IO.userError "decoded showcase plan differs from its closed instance"
  unless Battle.planOk view.tagCount view.capacityCount Battle.showcasePlanInstance do
    throw <| IO.userError "showcase plan instance is not structurally valid"
  let illfangs := (view.bridgeBosses.getD []).filter fun boss =>
    boss.mirrors == "Illfang the Kobold Lord"
  unless illfangs == [Battle.illfangBridgeInstance] do
    throw <| IO.userError "decoded Illfang bridge is absent, duplicated, or differs from its closed instance"
  let some illfangSpecies := view.species[Battle.illfangBridgeInstance.species]? |
    throw <| IO.userError "Illfang bridge points outside the decoded species table"
  unless illfangSpecies.name == "illfang" do
    throw <| IO.userError "Illfang bridge species ID does not name the decoded illfang species"
  unless Battle.bossBridgeOk view.tagCount view.species.length view.doctrineCount
      view.statusCount view.equipmentCount Battle.illfangBridgeInstance do
    throw <| IO.userError "Illfang bridge instance violates decoded ID or phase bounds"
  let bytesOf (role : Role) : ByteArray :=
    if role == .world then worldBytes else if role == .battle then battleBytes else ByteArray.empty
  unless crossFault bytesOf == none do
    throw <| IO.userError "paired retained world/battle bytes violate the modeled cross-pack checks"
  IO.println s!"release_id={manifest.id}"
  IO.println s!"manifest_blake3={hex manifestBytes}"
  IO.println s!"engine_identity={manifest.engine.semantics}"
  IO.println s!"battle_blake3={entry.digest}"
  IO.println s!"battle_length={entry.length}"
  IO.println "showcase_body_plan_id=18 instance=matched theorem=showcase_plan_instance_valid"
  IO.println "illfang_bridge=matched theorem=illfang_bridge_instance_valid"
  IO.println s!"cross_pack_fault=none world_blake3={worldEntry.digest} battle_blake3={entry.digest}"
  IO.println s!"view_counts=tags:{view.tagCount},capacities:{view.capacityCount},species:{view.species.length},doctrines:{view.doctrineCount},statuses:{view.statusCount},equipment:{view.equipmentCount}"
  IO.println "subject_is_closing_release=false"
  IO.println s!"plan_term={reprStr Battle.showcasePlanInstance}"
  IO.println s!"illfang_term={reprStr Battle.illfangBridgeInstance}"

def main (args : List String) : IO UInt32 := do
  match args with
  | [root] =>
    try
      check root
      pure 0
    catch err =>
      IO.eprintln err.toString
      pure 1
  | _ =>
    IO.eprintln "usage: ShowcaseEvidence <release-directory>"
    pure 2

end Aincrad.Content.ShowcaseEvidence

def main (args : List String) : IO UInt32 := Aincrad.Content.ShowcaseEvidence.main args
