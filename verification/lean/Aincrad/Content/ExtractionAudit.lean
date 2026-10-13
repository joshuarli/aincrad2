import Aincrad.Content.Release

namespace Aincrad.Content.ExtractionAudit

open Aincrad.Content
open Aincrad.Content.Json

private def auditDigest : String := String.ofList (List.replicate 64 'a')

private def producer : JV := .obj [
  ("semantics_source_id", .str auditDigest),
  ("producer_source_id", .str auditDigest),
  ("source_commit", .null),
  ("dirty", .bool false),
  ("toolchain", .str "lean-audit")]

private def inputs (format players floors variant : JV) : JV := .obj [
  ("format", format),
  ("sources", .arr []),
  ("overlays", .arr []),
  ("calibration_digest", .str auditDigest),
  ("players", players),
  ("floors", floors),
  ("development_variant", variant),
  ("producer", producer)]

private def developmentVariant (disabled : List String) : JV := .obj [
  ("format", .int 1),
  ("baseline_world_overlays", .arr []),
  ("numeric_override", .null),
  ("disabled_subsystems", .arr (disabled.map JV.str))]

private def calibration (format players : JV) (floors : List JV) : JV := .obj [
  ("format", format),
  ("calibration_digest", .str auditDigest),
  ("calibration_identity_hex", .str auditDigest),
  ("calibration_description", .str "é"),
  ("profile", .obj [
    ("format", .int 1),
    ("parent_digest", .null),
    ("controls", .obj [])]),
  ("profile_digest", .str auditDigest),
  ("world_fingerprint", .str auditDigest),
  ("battle_fingerprint", .str auditDigest),
  ("players", players),
  ("floors", .arr floors)]

private def payloadEntry (role : Role) (length : String) (format : JV) : JV := .obj [
  ("role", .str role.token),
  ("path", .str role.filename),
  ("length_decimal", .str length),
  ("blake3", .str auditDigest),
  ("format_version", format)]

private def auditEntries : List JV := Role.all.map fun role =>
  payloadEntry role "1" (.int role.format)

private def manifest (originClass : String) (entries : List JV) : JV := .obj [
  ("release_format", .int 1),
  ("release_id", .str auditDigest),
  ("core", .obj [
    ("engine_requirement", .obj [
      ("engine_contract_version", .int 1),
      ("semantics_source_id", .str auditDigest),
      ("required_causal_features", .arr []),
      ("supported_time_contract", .str "checked-u32-minutes-subminute-millis-v2")]),
    ("origin", .obj [
      ("class", .str originClass),
      ("recipe_digest", .str auditDigest)]),
    ("entries", .arr entries)])]

private def manifestCoreValid (value : JV) : Bool :=
  match decodeManifest value with
  | none => false
  | some decoded => match validateCore decoded with
    | .ok _ => true
    | .error _ => false

#guard Role.all.map Role.token =
  ["build-inputs", "effective-calibration", "world", "battle", "narration", "story", "codex", "telling"]

example : ∀ role : Role, role ∈ Role.all := by
  intro role
  cases role <;> decide

#guard (decodeManifest (manifest "authored" auditEntries)).isSome

#guard (decodeManifest (manifest "future-origin" auditEntries)).isNone

#guard ((decodeManifest (manifest "authored" auditEntries)).map (fun decoded => decoded.entries.map (·.role))) == some Role.all

#guard manifestCoreValid (manifest "authored" auditEntries)

#guard !(manifestCoreValid (manifest "authored" auditEntries.reverse))

#guard ((decodeManifest (manifest "authored" auditEntries)).map (fun decoded => decoded.entries.map (·.length))) == some (List.replicate 8 "1")

#guard (decodeInputs (inputs (.int 1) .null .null .null)).isSome

#guard (decodeInputs (inputs (.int 4294967295) (.int 65535) (.int 255) .null)).isSome

#guard (decodeInputs (inputs (.int 4294967296) .null .null .null)).isNone

#guard (decodeInputs (inputs (.int 1) (.int 65536) .null .null)).isNone

#guard (decodeInputs (inputs (.int 1) .null (.int 256) .null)).isNone

#guard (decodeInputs (inputs (.int 1) .null .null (developmentVariant
  ["eating", "leisure", "medicine", "shelf", "styles", "cast", "gossip"]))).isSome

#guard (decodeInputs (inputs (.int 1) .null .null (developmentVariant ["future-subsystem"]))).isNone

#guard (decodeCalibration (calibration (.int 4294967295) (.int 65535)
  [.int 0, .int 255])).isSome

#guard (decodeCalibration (calibration (.int 4294967296) (.int 1) [])).isNone

#guard (decodeCalibration (calibration (.int 1) (.int 65536) [])).isNone

#guard (decodeCalibration (calibration (.int 1) (.int 1) [.int 256])).isNone

example : "é".toUTF8.size = 2 := by
  rfl

#guard Role.packs.map (fun role => (Pack.frame role ByteArray.empty).magic) =
  ["A2PK", "A2BP", "A2BN", "A2ST", "A2CX", "A2TL"]

#guard Role.packs.map (fun role => (Pack.frame role ByteArray.empty).format) = [85, 17, 16, 9, 4, 5]

#guard Role.packs.map (fun role => ((Pack.frame role ByteArray.empty).fingerprint).isSome) =
  [false, false, false, true, true, true]

#guard (Body.v16 (ByteArray.mk #[0xff, 0xff, 0x03]) 0).isSome

#guard (Body.v16 (ByteArray.mk #[0x80, 0x80, 0x04]) 0).isNone

private def denseGraph : Body.Graph := {
  locations := [Body.Loc.mk 0 1 2 none],
  edges := [Body.Edge.mk 0 0 0] }

private def sparseGraph : Body.Graph := {
  locations := [Body.Loc.mk 1 1 2 none],
  edges := [] }

#guard Body.graphFault denseGraph == none

#guard Body.graphFault sparseGraph == some "location-ids-not-dense"

end Aincrad.Content.ExtractionAudit
