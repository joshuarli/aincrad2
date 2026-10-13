import Aincrad.Content.Json

/-!
The release roster, its constants and its failure classes.

Everything here is stated from the format document and the loader's constants; the
values are the version a reader of this profile enforces. `Err.token` is the wire name of
a failure: the variant name of the production error in kebab case, the payload role when
the variant carries one, and for `invalid-manifest` a reason token naming which of the
loader's checks refused.
-/

namespace Aincrad.Content

open Json

/-- The eight payload roles, in identity order. The manifest is not a role: it does not
list itself. -/
inductive Role where
  | buildInputs | effectiveCalibration | world | battle | narration | story | codex | telling
  deriving DecidableEq, Repr

def Role.all : List Role :=
  [.buildInputs, .effectiveCalibration, .world, .battle, .narration, .story, .codex, .telling]

def Role.token : Role → String
  | .buildInputs => "build-inputs"
  | .effectiveCalibration => "effective-calibration"
  | .world => "world"
  | .battle => "battle"
  | .narration => "narration"
  | .story => "story"
  | .codex => "codex"
  | .telling => "telling"

def Role.ofToken? (s : String) : Option Role := Role.all.find? (·.token == s)

def Role.filename : Role → String
  | .buildInputs => "build-inputs.json"
  | .effectiveCalibration => "effective-calibration.json"
  | .world => "content.pack"
  | .battle => "battle.pack"
  | .narration => "battle-text.pack"
  | .story => "story.pack"
  | .codex => "codex.pack"
  | .telling => "telling.pack"

/-- The format number each role carries today. -/
def Role.format : Role → Nat
  | .buildInputs => 1
  | .effectiveCalibration => 2
  | .world => 85
  | .battle => 17
  | .narration => 16
  | .story => 9
  | .codex => 4
  | .telling => 5

def Role.isJson : Role → Bool
  | .buildInputs | .effectiveCalibration => true
  | _ => false

/-- The pack roles in the order the loader decodes them. -/
def Role.packs : List Role := [.world, .battle, .narration, .story, .codex, .telling]

def manifestName : String := "release.json"
def releaseFormat : Nat := 1
def buildInputsFormat : Nat := 1
def developmentVariantFormat : Nat := 1
def engineContractVersion : Nat := 1
def timeContract : String := "checked-u32-minutes-subminute-millis-v2"

def maxManifestBytes : Nat := 64 * 1024
def maxJsonBytes : Nat := 8 * 1024 * 1024
def maxPackBytes : Nat := 32 * 1024 * 1024
def maxTotalBytes : Nat := 128 * 1024 * 1024

def Role.limit (r : Role) : Nat := if r.isJson then maxJsonBytes else maxPackBytes

/-- The nine names of a release directory. -/
def rosterNames : List String := manifestName :: Role.all.map Role.filename

/-- Why the loader refuses. The payload of `invalidManifest` names the check. -/
inductive Err where
  | unsupportedReleaseFormat
  | unsupportedDevelopmentVariantFormat
  | invalidManifest (reason : String)
  | invalidJson (payload : String)
  | duplicateField (payload : String)
  | duplicateRole
  | missingPayload (role : Role)
  | unsafePath
  | unexpectedPayload
  | inputLimitExceeded (role : Option Role)
  | lengthMismatch (role : Role)
  | digestMismatch (role : Role)
  | releaseIdentityMismatch
  | unsupportedPackFormat (role : Role)
  | packDecode (role : Role)
  | trailingPackData (role : Role)
  | decodeLimitExceeded (role : Role)
  | packLinkMismatch (role : Role)
  | invalidRuntimeContent (role : Role)
  | packLinkOther
  | engineMismatch
  | io
  deriving DecidableEq, Repr

def Err.token : Err → String
  | .unsupportedReleaseFormat => "unsupported-release-format"
  | .unsupportedDevelopmentVariantFormat => "unsupported-development-variant-format"
  | .invalidManifest r => "invalid-manifest-" ++ r
  | .invalidJson p => "invalid-json-" ++ p
  | .duplicateField p => "duplicate-field-" ++ p
  | .duplicateRole => "duplicate-role"
  | .missingPayload r => "missing-payload-" ++ r.token
  | .unsafePath => "unsafe-path"
  | .unexpectedPayload => "unexpected-payload"
  | .inputLimitExceeded none => "input-limit-exceeded"
  | .inputLimitExceeded (some r) => "input-limit-exceeded-" ++ r.token
  | .lengthMismatch r => "length-mismatch-" ++ r.token
  | .digestMismatch r => "digest-mismatch-" ++ r.token
  | .releaseIdentityMismatch => "release-identity-mismatch"
  | .unsupportedPackFormat r => "unsupported-pack-format-" ++ r.token
  | .packDecode r => "pack-decode-" ++ r.token
  | .trailingPackData r => "trailing-pack-data-" ++ r.token
  | .decodeLimitExceeded r => "decode-limit-exceeded-" ++ r.token
  | .packLinkMismatch r => "pack-link-mismatch-" ++ r.token
  | .invalidRuntimeContent r => "invalid-runtime-content-" ++ r.token
  | .packLinkOther => "pack-link-mismatch-other"
  | .engineMismatch => "engine-mismatch"
  | .io => "io"

/-! ### Typed documents -/

/-- A digest is 64 lowercase hexadecimal characters. -/
def isDigest (s : String) : Bool :=
  s.length == 64 && s.all fun c => c.isDigit || ('a' ≤ c && c ≤ 'f')

structure Engine where
  contract : Nat
  semantics : String
  features : List String
  time : String
  deriving Repr, DecidableEq

structure Entry where
  role : Role
  path : String
  /-- The decimal string exactly as written. -/
  length : String
  digest : String
  format : Nat
  deriving Repr

structure Manifest where
  format : Nat
  id : String
  engine : Engine
  recipe : String
  entries : List Entry
  deriving Repr

structure Source where
  path : String
  digest : String
  deriving Repr

structure Group where
  name : String
  sources : List Source
  deriving Repr

structure Override where
  selector : String
  value : String
  deriving Repr

structure Variant where
  format : Nat
  baseline : List Group
  override_ : Option Override
  disabled : List String
  deriving Repr

structure Producer where
  semantics : String
  producer : String
  commit : Option String
  dirty : Bool
  toolchain : String
  deriving Repr

structure Inputs where
  format : Nat
  sources : List Source
  overlays : List Group
  calibration : String
  players : Option Nat
  floors : Option Nat
  variant : Option Variant
  producer : Producer
  deriving Repr

structure Profile where
  format : Nat
  parent : Option String
  /-- The `controls` tree, kept as read: its interior is not typed by this reader. -/
  controls : JV
  deriving Repr

structure Calibration where
  format : Nat
  digest : String
  identityHex : String
  description : String
  profile : Profile
  profileDigest : String
  world : String
  battle : String
  players : Nat
  floors : List Nat
  deriving Repr

/-! ### Reading typed documents from a parsed value

A failure is a single outcome: the production reader reports every typed fault as
invalid JSON of that payload. -/

def members : JV → Option (List (String × JV))
  | .obj ms => some ms
  | _ => none

/-- An object whose keys are all among `allowed`. -/
def closed (v : JV) (allowed : List String) : Option (List (String × JV)) := do
  let ms ← members v
  if ms.all (fun (k, _) => allowed.contains k) then some ms else none

private def req (ms : List (String × JV)) (k : String) : Option JV := ms.lookup k

private def optional (ms : List (String × JV)) (k : String) : JV := (ms.lookup k).getD .null

def uint (bound : Nat) : JV → Option Nat
  | .int n => if 0 ≤ n && n < bound then some n.toNat else none
  | _ => none

private def text : JV → Option String
  | .str s => some s
  | _ => none

private def digest : JV → Option String
  | .str s => if isDigest s then some s else none
  | _ => none

private def list (f : JV → Option α) : JV → Option (List α)
  | .arr xs => xs.mapM f
  | _ => none

private def option (f : JV → Option α) : JV → Option (Option α)
  | .null => some none
  | v => (f v).map some

private def boolean : JV → Option Bool
  | .bool b => some b
  | _ => none

private def decodeEngine (v : JV) : Option Engine := do
  let ms ← closed v ["engine_contract_version", "semantics_source_id", "required_causal_features",
    "supported_time_contract"]
  pure { contract := ← uint (2 ^ 32) (← req ms "engine_contract_version")
         semantics := ← digest (← req ms "semantics_source_id")
         features := ← list text (← req ms "required_causal_features")
         time := ← text (← req ms "supported_time_contract") }

private def decodeEntry (v : JV) : Option Entry := do
  let ms ← closed v ["role", "path", "length_decimal", "blake3", "format_version"]
  pure { role := ← Role.ofToken? (← text (← req ms "role"))
         path := ← text (← req ms "path")
         length := ← text (← req ms "length_decimal")
         digest := ← digest (← req ms "blake3")
         format := ← uint (2 ^ 32) (← req ms "format_version") }

def decodeManifest (v : JV) : Option Manifest := do
  let ms ← closed v ["release_format", "release_id", "core"]
  let core ← closed (← req ms "core") ["engine_requirement", "origin", "entries"]
  let origin ← closed (← req core "origin") ["class", "recipe_digest"]
  if (← text (← req origin "class")) != "authored" then none
  pure { format := ← uint (2 ^ 32) (← req ms "release_format")
         id := ← digest (← req ms "release_id")
         engine := ← decodeEngine (← req core "engine_requirement")
         recipe := ← digest (← req origin "recipe_digest")
         entries := ← list decodeEntry (← req core "entries") }

private def decodeSource (v : JV) : Option Source := do
  let ms ← closed v ["path", "blake3"]
  pure { path := ← text (← req ms "path"), digest := ← digest (← req ms "blake3") }

private def decodeGroup (v : JV) : Option Group := do
  let ms ← closed v ["name", "sources"]
  pure { name := ← text (← req ms "name"), sources := ← list decodeSource (← req ms "sources") }

private def subsystems : List String :=
  ["eating", "leisure", "medicine", "shelf", "styles", "cast", "gossip"]

private def decodeOverride (v : JV) : Option Override := do
  let ms ← closed v ["canonical_selector", "value_decimal"]
  pure { selector := ← text (← req ms "canonical_selector"), value := ← text (← req ms "value_decimal") }

private def decodeVariant (v : JV) : Option Variant := do
  let ms ← closed v ["format", "baseline_world_overlays", "numeric_override", "disabled_subsystems"]
  let disabled ← list text (← req ms "disabled_subsystems")
  if !disabled.all subsystems.contains then none
  pure { format := ← uint (2 ^ 32) (← req ms "format")
         baseline := ← list decodeGroup (← req ms "baseline_world_overlays")
         override_ := ← option decodeOverride (optional ms "numeric_override")
         disabled }

private def decodeProducer (v : JV) : Option Producer := do
  let ms ← closed v ["semantics_source_id", "producer_source_id", "source_commit", "dirty", "toolchain"]
  pure { semantics := ← digest (← req ms "semantics_source_id")
         producer := ← digest (← req ms "producer_source_id")
         commit := ← option text (optional ms "source_commit")
         dirty := ← boolean (← req ms "dirty")
         toolchain := ← text (← req ms "toolchain") }

def decodeInputs (v : JV) : Option Inputs := do
  let ms ← closed v ["format", "sources", "overlays", "calibration_digest", "players", "floors",
    "development_variant", "producer"]
  pure { format := ← uint (2 ^ 32) (← req ms "format")
         sources := ← list decodeSource (← req ms "sources")
         overlays := ← list decodeGroup (← req ms "overlays")
         calibration := ← digest (← req ms "calibration_digest")
         players := ← option (uint (2 ^ 16)) (optional ms "players")
         floors := ← option (uint (2 ^ 8)) (optional ms "floors")
         variant := ← option decodeVariant (optional ms "development_variant")
         producer := ← decodeProducer (← req ms "producer") }

private def decodeProfile (v : JV) : Option Profile := do
  let ms ← closed v ["format", "parent_digest", "controls"]
  let controls ← req ms "controls"
  let _ ← members controls
  pure { format := ← uint (2 ^ 32) (← req ms "format")
         parent := ← option text (← req ms "parent_digest")
         controls }

def decodeCalibration (v : JV) : Option Calibration := do
  let ms ← closed v ["format", "calibration_digest", "calibration_identity_hex",
    "calibration_description", "profile", "profile_digest", "world_fingerprint",
    "battle_fingerprint", "players", "floors"]
  pure { format := ← uint (2 ^ 32) (← req ms "format")
         digest := ← digest (← req ms "calibration_digest")
         identityHex := ← text (← req ms "calibration_identity_hex")
         description := ← text (← req ms "calibration_description")
         profile := ← decodeProfile (← req ms "profile")
         profileDigest := ← digest (← req ms "profile_digest")
         world := ← digest (← req ms "world_fingerprint")
         battle := ← digest (← req ms "battle_fingerprint")
         players := ← uint (2 ^ 16) (← req ms "players")
         floors := ← list (uint (2 ^ 8)) (← req ms "floors") }

end Aincrad.Content
