import Aincrad.Content.Pack
import Aincrad.Content.Body
import Aincrad.Content.Battle
import Aincrad.Content.BattlePackReader
import Aincrad.Content.Codex
import Aincrad.Content.Narration
import Aincrad.Content.Story
import Aincrad.Content.Telling
import Aincrad.Content.WorldPackReader
import Aincrad.Content.WorldSave

/-!
Release acceptance as the loader orders it, over a snapshot of the directory.

The stages, in the order the loader meets them: the root, the manifest (bounded, parsed,
validated), the exact roster, each payload (length, digest), the two JSON documents, the
recipe digest, the pack headers and bounded body readers, the links the headers state,
and the metadata the documents state about one another. All six pack readers check their
complete encoded bodies. World additionally retains only the selected location-graph
runtime checks; its body projection is not full runtime validation. `Accepted.beyond`
lists what the verdict does not cover.

BLAKE3 is the only hash. The loader never derives content from a digest; neither does
this function: a payload is accepted when the digest of its retained bytes equals the
manifest's digest, and a digest equality is not proved to be a content equality (see
`Aincrad.Content.Hash`).
-/

namespace Aincrad.Content

open Json

/-! ### What the directory looks like -/

inductive Kind where
  | file | symlink | dir | other
  deriving DecidableEq, Repr

/-- What one named entry of the directory looked like to a read that does not follow
links. `regular` carries the size and, when the size is within the largest bound, the
retained bytes. -/
inductive Obs where
  | missing
  | irregular (kind : Kind)
  | regular (size : Nat) (bytes : ByteArray)

structure Snapshot where
  /-- The artifact root, or `none` when it cannot be examined. -/
  root : Option Kind
  /-- The directory listing in the order the host returned it, or `none` when unreadable. -/
  listing : Option (List (String × Kind))
  files : List (String × Obs)

def Snapshot.obs (s : Snapshot) (name : String) : Obs := (s.files.lookup name).getD .missing

/-! ### Digests -/

def hex (b : ByteArray) : String := Blake3.hex b

private def releaseDomain : ByteArray := "aincrad2-release-core-v1".toUTF8.push 0
private def profileDomain : ByteArray := "a2-calibration-profile-v1".toUTF8.push 0

private def le64 (n : Nat) : ByteArray :=
  (List.range 8).foldl (fun acc i => acc.push ((n >>> (8 * i)) &&& 255).toUInt8) ByteArray.empty

/-! ### Canonical documents -/

private def jstr (s : String) : JV := .str s
private def jnum (n : Nat) : JV := .int n

private def engineJV (e : Engine) : JV :=
  .obj [("engine_contract_version", jnum e.contract), ("required_causal_features", .arr (e.features.map jstr)),
    ("semantics_source_id", jstr e.semantics), ("supported_time_contract", jstr e.time)]

private def entryJV (e : Entry) : JV :=
  .obj [("blake3", jstr e.digest), ("format_version", jnum e.format), ("length_decimal", jstr e.length),
    ("path", jstr e.path), ("role", jstr e.role.token)]

/-- The core whose canonical text the release identifier hashes. -/
def coreJV (m : Manifest) : JV :=
  .obj [("engine_requirement", engineJV m.engine),
    ("entries", .arr (m.entries.map entryJV)),
    ("origin", .obj [("class", jstr "authored"), ("recipe_digest", jstr m.recipe)])]

private def sourceJV (s : Source) : JV := .obj [("blake3", jstr s.digest), ("path", jstr s.path)]
private def groupJV (g : Group) : JV :=
  .obj [("name", jstr g.name), ("sources", .arr (g.sources.map sourceJV))]
private def optJV (f : α → JV) : Option α → JV
  | none => .null
  | some a => f a

def inputsJV (i : Inputs) : JV :=
  .obj [("calibration_digest", jstr i.calibration),
    ("development_variant", optJV (fun v =>
      .obj [("baseline_world_overlays", .arr (v.baseline.map groupJV)),
        ("disabled_subsystems", .arr (v.disabled.map jstr)),
        ("format", jnum v.format),
        ("numeric_override", optJV (fun o =>
          .obj [("canonical_selector", jstr o.selector), ("value_decimal", jstr o.value)]) v.override_)])
      i.variant),
    ("floors", optJV jnum i.floors), ("format", jnum i.format),
    ("overlays", .arr (i.overlays.map groupJV)), ("players", optJV jnum i.players),
    ("producer", .obj [("dirty", .bool i.producer.dirty), ("producer_source_id", jstr i.producer.producer),
      ("semantics_source_id", jstr i.producer.semantics),
      ("source_commit", optJV jstr i.producer.commit), ("toolchain", jstr i.producer.toolchain)]),
    ("sources", .arr (i.sources.map sourceJV))]

private def profileJV (p : Profile) : JV :=
  .obj [("controls", p.controls), ("format", jnum p.format), ("parent_digest", optJV jstr p.parent)]

/-! ### Validation, check by check -/

private def invalid (reason : String) : Err := .invalidManifest reason

/-- The value of a string of decimal digits (the value of the digits it has). Written on
the character list so that closed instances evaluate in the kernel. -/
def decimalValue (s : String) : Nat :=
  s.toList.foldl (fun n c => n * 10 + (c.toNat - 48)) 0

/-- A canonical decimal: at least one digit, only digits, no leading zero unless it is
the single digit zero. -/
def isCanonicalDecimal (s : String) : Bool :=
  let cs := s.toList
  !cs.isEmpty && cs.all Char.isDigit && !(cs.length > 1 && cs.head? == some '0')

/-- One entry's own checks, in the loader's order (after the duplicate-role test). -/
def entryError (en : Entry) : Option Err :=
  if en.path != en.role.filename then some .unsafePath
  else if en.format != en.role.format then some (.unsupportedPackFormat en.role)
  else if !isCanonicalDecimal en.length then some (invalid "length-not-canonical")
  else if decimalValue en.length ≥ 2 ^ 64 then some (invalid "length-exceeds-u64")
  else if decimalValue en.length > en.role.limit then some (.inputLimitExceeded (some en.role))
  else none

/-- The loop over entries: duplicate role, the entry's own checks, then the running
total with a checked sum. Returns the total of the declared lengths. -/
def checkEntries : List Role → Nat → List Entry → Except Err Nat
  | _, total, [] => .ok total
  | seen, total, en :: rest =>
    if seen.contains en.role then .error .duplicateRole
    else
      match entryError en with
      | some e => .error e
      | none =>
        if total + decimalValue en.length ≥ 2 ^ 64 then .error (.inputLimitExceeded none)
        else checkEntries (en.role :: seen) (total + decimalValue en.length) rest

def engineError (e : Engine) : Option Err :=
  if e.contract != engineContractVersion || e.time != timeContract then some (invalid "engine-contract")
  else if !((e.features.zip (e.features.drop 1)).all fun (a, b) => decide (a < b)) ||
      e.features.any String.isEmpty then some (invalid "causal-features")
  else none

/-- `ReleaseCore::validate`: the checks in the loader's order. -/
def validateCore (m : Manifest) : Except Err Unit :=
  match engineError m.engine with
  | some e => .error e
  | none =>
    match checkEntries [] 0 m.entries with
    | .error e => .error e
    | .ok total =>
      if total > maxTotalBytes then .error (.inputLimitExceeded none)
      else
        match Role.all.find? (fun r => !(m.entries.any (·.role == r))) with
        | some r => .error (.missingPayload r)
        | none =>
          if m.entries.map (·.role) != Role.all then .error (invalid "entry-order") else .ok ()

/-- The release identifier: the digest of the core's canonical text under its domain. -/
def releaseId (m : Manifest) : Except Err String :=
  match canonical (coreJV m) with
  | some b => .ok (hex (releaseDomain ++ b))
  | none => .error (invalid "canonical-integers")

def validateManifest (m : Manifest) : Except Err Unit :=
  if m.format != releaseFormat then .error .unsupportedReleaseFormat
  else
    match validateCore m with
    | .error e => .error e
    | .ok _ =>
      match releaseId m with
      | .error e => .error e
      | .ok id => if id != m.id then .error .releaseIdentityMismatch else .ok ()

/-- The first entry, in listing order, that is not a regular roster file. -/
def rosterOffence : List (String × Kind) → Option Err
  | [] => none
  | (name, kind) :: rest =>
    if !rosterNames.contains name then some .unexpectedPayload
    else if kind != .file then some .unsafePath
    else rosterOffence rest

/-- The first roster name the listing lacks: payloads in role order, then the manifest. -/
def rosterGap (listing : List (String × Kind)) : Option Err :=
  match Role.all.find? (fun r => !listing.any (·.1 == r.filename)) with
  | some r => some (.missingPayload r)
  | none => if listing.any (·.1 == manifestName) then none else some (invalid "release-json-missing")

/-- `check_roster`. -/
def checkRoster (listing : List (String × Kind)) : Except Err Unit :=
  match rosterOffence listing with
  | some e => .error e
  | none =>
    match rosterGap listing with
    | some e => .error e
    | none => .ok ()

/-- A path is safe when it is a nonempty, slash-separated relative path whose components
are neither `.` at the start nor `..`, and contains no backslash. -/
def safePath (p : String) : Bool :=
  let comps := p.splitOn "/"
  !p.isEmpty && !p.contains '\\' && !p.startsWith "/" && !comps.contains ".." &&
    !(comps.head? == some "." )

private def sources (xs : List Source) : Except Err Unit := do
  if (xs.zip (xs.drop 1)).any fun (a, b) => !(decide (a.path < b.path)) then
    throw (invalid "source-order")
  for x in xs do
    unless safePath x.path do throw .unsafePath

private def groups (nameReason : String) (gs : List Group) : Except Err Unit := do
  for g in gs do
    if g.name.isEmpty then throw (invalid nameReason)
    sources g.sources

private def isControl (c : Char) : Bool := c.toNat < 0x20 || (0x7F ≤ c.toNat && c.toNat ≤ 0x9F)

/-- `str::parse::<i64>`: an optional sign, then digits. -/
private def parseI64 (s : String) : Option Int :=
  let (neg, body) :=
    if s.startsWith "-" then (true, s.drop 1) else if s.startsWith "+" then (false, s.drop 1) else (false, s)
  let b := body.toString
  if b.isEmpty || !b.all Char.isDigit then none
  else
    let n : Int := decimalValue b
    let v := if neg then -n else n
    if -(2 ^ 63) ≤ v && v ≤ 2 ^ 63 - 1 then some v else none

private def rsplitOnce (s sep : String) : Option (String × String) :=
  match s.splitOn sep with
  | [] | [_] => none
  | parts =>
    let rev := parts.reverse
    match rev with
    | last :: restRev =>
      let prefix_ := sep.intercalate restRev.reverse
      some (prefix_, last)
    | [] => none

private def validateOverride (o : Override) : Except Err Unit := do
  let some v := parseI64 o.value | throw (invalid "variant-number-range")
  if toString v != o.value then throw (invalid "variant-number-canonical")
  let sel := o.selector
  if sel.isEmpty || sel.utf8ByteSize > maxJsonBytes || sel.any isControl then
    throw (invalid "variant-selector-bounds")
  unless sel.endsWith "]" do throw (invalid "variant-selector-slot")
  let term := (sel.dropEnd 1).toString
  let arg := match rsplitOnce term ".arg[" with
    | some (p, idx) => !p.isEmpty && isCanonicalDecimal idx && decimalValue idx < 2 ^ 32
    | none => false
  let prop := match rsplitOnce term ".prop[" with
    | some (p, name) => !p.isEmpty && !name.isEmpty &&
        !name.any (fun c => c == '[' || c == ']' || c.isWhitespace)
    | none => false
  if !arg && !prop then throw (invalid "variant-selector-form")

private def validateVariant (v : Variant) : Except Err Unit := do
  if v.format != developmentVariantFormat then throw .unsupportedDevelopmentVariantFormat
  if let some o := v.override_ then validateOverride o
  let rec dup : List String → Bool
    | [] => false
    | x :: xs => xs.contains x || dup xs
  if dup v.disabled then throw (invalid "variant-duplicate-subsystem")

/-- `BuildInputs::validate`. -/
def validateInputs (i : Inputs) : Except Err Unit := do
  if i.format != buildInputsFormat then throw (.unsupportedPackFormat .buildInputs)
  sources i.sources
  groups "overlay-name" i.overlays
  if i.players == some 0 || i.floors == some 0 then throw (invalid "selection-zero")
  if let some v := i.variant then
    validateVariant v
    groups "baseline-overlay-name" v.baseline

def recipeDigest (i : Inputs) : Except Err String := do
  validateInputs i
  match canonical (inputsJV i) with
  | some b => .ok (hex b)
  | none => .error (invalid "canonical-integers")

/-- Digest of the effective profile: its canonical text, length-framed under its domain. -/
def profileDigest (p : Profile) : Except Err String :=
  match canonical (profileJV p) with
  | some b => .ok (hex (profileDomain ++ le64 b.size ++ b))
  | none => .error (invalid "canonical-integers")

private def hexBytes? (s : String) : Option ByteArray :=
  let cs := s.toList
  if cs.isEmpty || cs.length % 2 != 0 || !cs.all (fun c => c.isDigit || ('a' ≤ c && c ≤ 'f')) then none
  else
    let v (c : Char) : Nat := if c.isDigit then c.toNat - 48 else c.toNat - 87
    let rec go : List Char → List UInt8
      | a :: b :: rest => (v a * 16 + v b).toUInt8 :: go rest
      | _ => []
    some (ByteArray.mk (go cs).toArray)

/-- `EffectiveCalibration::validate`, without the check that needs the calibration's
identity bytes recomputed from its controls (not stated by this reader). -/
def validateCalibration (c : Calibration) : Except Err Unit := do
  if c.format != 2 then throw (.unsupportedPackFormat .effectiveCalibration)
  if c.description.trimAscii.isEmpty then throw (invalid "description-empty")
  if c.description.utf8ByteSize > maxJsonBytes then throw (.inputLimitExceeded (some .effectiveCalibration))
  let parentBad := match c.profile.parent with
    | some s => !isDigest s
    | none => false
  if c.profile.format != 1 || parentBad then throw (invalid "profile-envelope")
  if (← profileDigest c.profile) != c.profileDigest then throw (invalid "profile-identities")
  let some bytes := hexBytes? c.identityHex | throw (invalid "identity-not-hex")
  if hex bytes != c.digest then throw (invalid "identity-digest")
  if (c.floors.zip (c.floors.drop 1)).any fun (a, b) => a ≥ b then throw (invalid "floors-order")

/-! ### The verdict -/

structure Accepted where
  manifest : Manifest
  manifestDigest : String
  /-- The manifest bytes as read; the archival copy writes them back. -/
  manifestBytes : ByteArray
  inputs : Inputs
  recipe : String
  calibration : Calibration
  frames : List Pack.Frame
  /-- The bytes every later use reads: verification, decoding, execution and the
  archival copy all take these, and nothing re-reads the directory. -/
  retained : List (Role × ByteArray)
  /-- Facts the verdict does not cover, by name. -/
  beyond : List String

/-- Names of what an accepted frame leaves undecided. -/
def beyondFraming : List String :=
  ["calibration.identity-bytes", "calibration.players-floors", "packs.body", "profile.controls"]

def parseDoc (payload : String) (b : ByteArray) : Except Err JV :=
  match Json.parse b with
  | .ok v => .ok v
  | .error .syntax => .error (.invalidJson payload)
  | .error (.duplicate _) => .error (.duplicateField payload)

def manifestPayload : String := "manifest"

/-- The artifact root and the manifest file: bounded, regular, read once. -/
def readManifestBytes (s : Snapshot) : Except Err ByteArray :=
  match s.root with
  | none => .error .io
  | some k =>
    if k != .dir then .error .unsafePath
    else
      match s.obs manifestName with
      | .missing => .error .io
      | .irregular _ => .error .unsafePath
      | .regular size bytes =>
        if size > maxManifestBytes then .error (.inputLimitExceeded none) else .ok bytes

def parseManifest (b : ByteArray) : Except Err Manifest := do
  match decodeManifest (← parseDoc manifestPayload b) with
  | some m => pure m
  | none => throw (.invalidJson manifestPayload)

def parseInputs (b : ByteArray) : Except Err Inputs := do
  match decodeInputs (← parseDoc "build-inputs" b) with
  | some i => pure i
  | none => throw (.invalidJson "build-inputs")

def parseCalibration (b : ByteArray) : Except Err Calibration := do
  match decodeCalibration (← parseDoc "effective-calibration" b) with
  | some c => pure c
  | none => throw (.invalidJson "effective-calibration")

/-- The retained bytes of one declared payload: `read_payload`, for any digest function.
The file must be regular, exactly as long as declared, and have the declared digest. -/
def readPayloadWith (H : ByteArray → String) (s : Snapshot) (en : Entry) : Except Err ByteArray :=
  match s.obs en.role.filename with
  | .missing => .error (.missingPayload en.role)
  | .irregular _ => .error .unsafePath
  | .regular size bytes =>
    if size > decimalValue en.length then .error (.lengthMismatch en.role)
    else if bytes.size != decimalValue en.length then .error (.lengthMismatch en.role)
    else if H bytes != en.digest then .error (.digestMismatch en.role)
    else .ok bytes

/-- The loader's payload read: BLAKE3. -/
def readPayload (s : Snapshot) (en : Entry) : Except Err ByteArray := readPayloadWith hex s en

/-- Every declared payload, in manifest order. -/
def readPayloads (s : Snapshot) : List Entry → Except Err (List (Role × ByteArray))
  | [] => .ok []
  | en :: rest => do
    let b ← readPayload s en
    let more ← readPayloads s rest
    pure ((en.role, b) :: more)

/-- Map one Narration pack in native order: release-level format/header checks first, then
the body reader. `headerFault` starts this with an empty budget, so shared accounting with
earlier packs is not modeled. -/
def narrationPackFault (bytes : ByteArray) (limits : Decode.Limits) (initial : Decode.St) : Option Err :=
  match Pack.headerError .narration bytes with
  | some fault => some fault
  | none =>
    match Narration.read bytes limits initial with
    | .ok _ => none
    | .error (.unsupportedFormat _) => some (.unsupportedPackFormat .narration)
    | .error .decode => some (.packDecode .narration)
    | .error (.trailing _) => some (.trailingPackData .narration)
    | .error (.limit _ _) => some (.decodeLimitExceeded .narration)
    | .error .invalidBudget => some (.packDecode .narration)

/-- Map one Story pack in native order: release-level format/header checks first, then
the body reader. `headerFault` starts this with an empty budget, so shared accounting with
earlier packs is not modeled. -/
def storyPackFault (bytes : ByteArray) (limits : Decode.Limits) (initial : Decode.St) : Option Err :=
  match Pack.headerError .story bytes with
  | some fault => some fault
  | none =>
    match Story.read bytes limits initial with
    | .ok _ => none
    | .error (.unsupportedFormat _) => some (.unsupportedPackFormat .story)
    | .error .decode => some (.packDecode .story)
    | .error (.trailing _) => some (.trailingPackData .story)
    | .error (.limit _ _) => some (.decodeLimitExceeded .story)
    | .error .invalidBudget => some (.packDecode .story)

/-- Map one Telling pack in native order: release-level format/header checks first, then
the body reader. `headerFault` starts this with an empty budget, so shared accounting with
earlier packs is not modeled. -/
def tellingPackFault (bytes : ByteArray) (limits : Decode.Limits) (initial : Decode.St) : Option Err :=
  match Pack.headerError .telling bytes with
  | some fault => some fault
  | none =>
    match Telling.read bytes limits initial with
    | .ok _ => none
    | .error (.unsupportedFormat _) => some (.unsupportedPackFormat .telling)
    | .error .decode => some (.packDecode .telling)
    | .error (.trailing _) => some (.trailingPackData .telling)
    | .error (.limit _ _) => some (.decodeLimitExceeded .telling)
    | .error .invalidBudget => some (.packDecode .telling)

/-- Map one Battle pack in native order: release-level format/header checks first, then
the complete format-17 body reader. This is a data projection, not runtime validation.
The release route passes a fresh local budget; shared six-pack accounting is not modeled. -/
def battlePackFault (bytes : ByteArray) (limits : Decode.Limits) (initial : Decode.St) : Option Err :=
  match Pack.headerError .battle bytes with
  | some fault => some fault
  | none =>
    match BattlePackReader.read bytes limits initial with
    | .ok _ => none
    | .error .magic => some (.packDecode .battle)
    | .error (.format _ _) => some (.unsupportedPackFormat .battle)
    | .error .decode => some (.packDecode .battle)
    | .error (.trailing _) => some (.trailingPackData .battle)
    | .error (.limit _ _) => some (.decodeLimitExceeded .battle)
    | .error .invalidBudget => some (.packDecode .battle)

/-- World framing follows the native magic-first order, decodes the complete bounded
body and exact end, then checks embedded metadata format. On success, retain the selected
graph checks from the layout reader. A retired World can leave that semantic graph
projection opaque only after its complete wire body has decoded. `headerFault` supplies
a fresh local budget here; shared six-pack accounting is not modeled. -/
def worldPackFault (bytes : ByteArray) (limits : Decode.Limits) (initial : Decode.St) : Option Err :=
  match WorldPackReader.read bytes limits initial with
  | .error .notAPack => some (.packDecode .world)
  | .error (.unsupportedFormat _) => some (.unsupportedPackFormat .world)
  | .error .decode => some (.packDecode .world)
  | .error (.trailing _) => some (.trailingPackData .world)
  | .error (.embeddedFormat _) => some (.unsupportedPackFormat .world)
  | .error (.limit _ _) => some (.decodeLimitExceeded .world)
  | .error .invalidBudget => some (.packDecode .world)
  | .ok _ =>
    match Body.read bytes (Pack.headerLen .world) with
    | .fault => some (.packDecode .world)
    | .opaque => none
    | .graph graph => (Body.graphFault graph).map fun _ => .invalidRuntimeContent .world

/-- The first refusal among the six packs, in decode order: a header fault, a fault of the
complete body-reader fault for World, Battle, Narration, Story, Codex or Telling.
Body-reader budgets start locally for each pack. -/
def headerFault (bytesOf : Role → ByteArray) : Option Err :=
  Role.packs.findSome? fun r =>
    if r == .world then worldPackFault (bytesOf r) Decode.releaseLimits {}
    else if r == .battle then battlePackFault (bytesOf r) Decode.releaseLimits {}
    else if r == .narration then narrationPackFault (bytesOf r) Decode.releaseLimits {}
    else if r == .story then storyPackFault (bytesOf r) Decode.releaseLimits {}
    else if r == .telling then tellingPackFault (bytesOf r) Decode.releaseLimits {}
    else match Pack.headerError r (bytesOf r) with
    | some e => some e
    | none =>
      if r == .codex then
        match Codex.read (bytesOf r) Decode.releaseLimits {} with
        | .ok _ => none
        | .error (.unsupportedFormat _) => some (.unsupportedPackFormat r)
        | .error .decode => some (.packDecode r)
        | .error (.trailing _) => some (.trailingPackData r)
        | .error (.limit _ _) => some (.decodeLimitExceeded r)
        | .error .invalidBudget => some (.packDecode r)
      else none

/-- A full BattlePack body decode refusal is reported before later pack-link checks.
The accepted World route excludes the only earlier pack refusal. -/
theorem headerFault_battle_decode_precedes_links (bytesOf : Role → ByteArray)
    (worldAccepted : worldPackFault (bytesOf .world) Decode.releaseLimits {} = none)
    (battleHeader : Pack.headerError .battle (bytesOf .battle) = none)
    (battleDecode : BattlePackReader.read (bytesOf .battle) Decode.releaseLimits {} = .error .decode) :
    headerFault bytesOf = some (.packDecode .battle) := by
  simp [headerFault, Role.packs, worldAccepted, battlePackFault, battleHeader, battleDecode]

/-- After every pack is decoded: the battle pack's own validity, then the links between
the world and battle packs (calibration stamps, then mirrors). -/
def crossFault (bytesOf : Role → ByteArray) : Option Err :=
  match Battle.read (bytesOf .battle) (Pack.headerLen .battle) with
  | none => none
  | some v =>
    if (Battle.planFault v).isSome then some (.invalidRuntimeContent .battle)
    else if (Battle.bridgeBossFault v).isSome then some (.invalidRuntimeContent .battle)
    else
      match Body.readGraphAt (bytesOf .world) (Pack.headerLen .world) with
      | none => none
      | some (_, stamp, _) =>
        if (Battle.stampFault stamp v.stamp).isSome then some .packLinkOther
        else
          match Battle.worldMonsters (bytesOf .world) (Pack.headerLen .world) with
          | none => none
          | some names => if (Battle.mirrorFault names v.species).isSome then some .packLinkOther else none

theorem crossFault_none_requires_battle_bridge (bytesOf : Role → ByteArray) (v : Battle.View)
    (readBattle : Battle.read (bytesOf .battle) (Pack.headerLen .battle) = some v)
    (accepted : crossFault bytesOf = none) :
    Battle.bridgeBossFault v = none := by
  cases plan : Battle.planFault v with
  | some fault => simp [crossFault, readBattle, plan] at accepted
  | none =>
    cases bridge : Battle.bridgeBossFault v with
    | some fault => simp [crossFault, readBattle, plan, bridge] at accepted
    | none => rfl

/-- What the body reading adds to the world pack's frame: the graph's size and a digest of
its edge endpoints (two little-endian 16-bit numbers per edge). -/
def worldGraphExtra (d : ByteArray) : List (String × JV) :=
  let monsters : List (String × JV) :=
    match Battle.worldMonsters d (Pack.headerLen .world) with
    | some names =>
      [("monster_count", .int names.length),
       ("monster_names_blake3", .str (hex (String.toUTF8 ("\n".intercalate names))))]
    | none => []
  let stamp : List (String × JV) :=
    match Body.readGraphAt d (Pack.headerLen .world) with
    | some (_, st, _) => [("stamp", match st with | some x => .str x | none => .null)]
    | none => []
  monsters ++ stamp ++
  match Body.read d (Pack.headerLen .world) with
  | .graph g =>
    let bytes := g.edges.foldl (fun (acc : ByteArray) e =>
      (((acc.push (e.src % 256).toUInt8).push (e.src / 256).toUInt8).push (e.dst % 256).toUInt8).push
        (e.dst / 256).toUInt8) ByteArray.empty
    [("edge_count", .int g.edges.length), ("edge_endpoints_blake3", .str (hex bytes)),
     ("location_count", .int g.locations.length)]
  | _ => []

/-- What the body reading adds to the battle pack's frame. -/
def battleExtra (d : ByteArray) : List (String × JV) :=
  match Battle.read d (Pack.headerLen .battle) with
  | some v =>
    [("body_count", .int v.bodies.length),
     ("capacity_count", .int v.capacityCount),
     ("mirrored_species_count", .int (v.species.filter fun s => s.mirrors.isSome).length),
     ("part_count", .int (v.bodies.foldl (fun n b => n + b.parts.length) 0)),
     ("species_count", .int v.species.length),
     ("stamp", match v.stamp with | some x => .str x | none => .null),
     ("tag_count", .int v.tagCount)]
  | none => []

/-- The frames of the six packs, from the bytes. -/
def framesOf (bytesOf : Role → ByteArray) : List Pack.Frame :=
  Role.packs.map fun r =>
    let f := Pack.frame r (bytesOf r)
    if r == .world then { f with extra := f.extra ++ worldGraphExtra (bytesOf r) }
    else if r == .battle then { f with extra := f.extra ++ battleExtra (bytesOf r) }
    else f

/-- The first link the headers state that does not hold, under the assumption that a
retained pack is its canonical encoding (so a fingerprint is the digest of the bytes). -/
def linkFault (bytesOf : Role → ByteArray) (frames : List Pack.Frame) : Option Err :=
  let worldDigest := hex (bytesOf .world)
  let battleDigest := hex (bytesOf .battle)
  let fp (r : Role) : String := ((frames.find? (·.role == r)).bind (·.fingerprint)).getD ""
  let narrationBattle : String :=
    match (frames.find? (·.role == .narration)).bind (fun f => f.extra.lookup "battle_fingerprint") with
    | some (.str x) => x
    | _ => ""
  if narrationBattle != battleDigest then some (.packLinkMismatch .narration)
  else
    [Role.story, .codex, .telling].findSome? fun r =>
      if fp r != worldDigest then some (.packLinkMismatch r) else none

/-- The metadata the documents state about one another and about the packs. -/
def metadataCheck (m : Manifest) (inputs : Inputs) (cal : Calibration)
    (worldDigest battleDigest : String) : Except Err Unit := do
  validateInputs inputs
  validateCalibration cal
  if inputs.producer.semantics != m.engine.semantics || inputs.calibration != cal.digest then
    throw (invalid "recipe-identity")
  if cal.world != worldDigest || cal.battle != battleDigest then throw (invalid "report-packs")
  if inputs.players.any (· != cal.players) || inputs.floors.any (fun f => cal.floors.getLast? != some f) then
    throw (invalid "selection")

/-- The stages after the payloads were read, from the retained bytes only. -/
def afterPayloads (m : Manifest) (manifestBytes : ByteArray) (payloads : List (Role × ByteArray)) :
    Except Err Accepted :=
  let bytesOf (r : Role) : ByteArray := (payloads.lookup r).getD ByteArray.empty
  match parseInputs (bytesOf .buildInputs) with
  | .error e => .error e
  | .ok inputs =>
  match parseCalibration (bytesOf .effectiveCalibration) with
  | .error e => .error e
  | .ok cal =>
  match recipeDigest inputs with
  | .error e => .error e
  | .ok recipe =>
  if recipe != m.recipe then .error (invalid "recipe-digest")
  else
    match headerFault bytesOf with
    | some e => .error e
    | none =>
      let frames := framesOf bytesOf
      match crossFault bytesOf with
      | some e => .error e
      | none =>
      match linkFault bytesOf frames with
      | some e => .error e
      | none =>
        match metadataCheck m inputs cal (hex (bytesOf .world)) (hex (bytesOf .battle)) with
        | .error e => .error e
        | .ok _ =>
          .ok { manifest := m, manifestDigest := hex manifestBytes, manifestBytes, inputs, recipe, calibration := cal,
                frames, retained := payloads, beyond := beyondFraming }

/-- The loader on a snapshot. Equal verdicts for a release the production loader
accepts; for a release whose refusal needs a pack body, an acceptance with `beyond`. -/
def inspect (s : Snapshot) : Except Err Accepted :=
  match readManifestBytes s with
  | .error e => .error e
  | .ok mb =>
  match parseManifest mb with
  | .error e => .error e
  | .ok m =>
  match validateManifest m with
  | .error e => .error e
  | .ok _ =>
  match s.listing with
  | none => .error .io
  | some l =>
  match checkRoster l with
  | .error e => .error e
  | .ok _ =>
  match readPayloads s m.entries with
  | .error e => .error e
  | .ok ps => afterPayloads m mb ps

/-! ### Execution compatibility -/

/-- Execution requires the complete descriptor to equal the host's. Inspection never
asks: a release whose descriptor differs from the host's is inspected and not run. -/
def executes (required host : Engine) : Bool := required == host


/-! ## What acceptance implies

These statements are about the model above. They say what an accepted snapshot looks
like; the production loader is held to the same by the corpus and the conformance runs. -/

section Roster

theorem rosterOffence_none_iff (l : List (String × Kind)) :
    rosterOffence l = none ↔ ∀ e ∈ l, e.1 ∈ rosterNames ∧ e.2 = Kind.file := by
  induction l with
  | nil => simp [rosterOffence]
  | cons e rest ih =>
    obtain ⟨name, kind⟩ := e
    unfold rosterOffence
    by_cases h1 : name ∈ rosterNames <;> by_cases h2 : kind = Kind.file <;>
      simp [h1, h2, ih]

theorem any_fst_iff (l : List (String × Kind)) (n : String) :
    l.any (·.1 == n) = true ↔ ∃ e ∈ l, e.1 = n := by
  rw [List.any_eq_true]
  constructor <;> rintro ⟨e, he, h⟩ <;> exact ⟨e, he, by simpa using h⟩

theorem rosterGap_none_iff (l : List (String × Kind)) :
    rosterGap l = none ↔ ∀ n ∈ rosterNames, ∃ e ∈ l, e.1 = n := by
  unfold rosterGap
  have hnames : rosterNames = manifestName :: Role.all.map Role.filename := rfl
  constructor
  · intro h n hn
    rw [hnames, List.mem_cons, List.mem_map] at hn
    cases hfind : Role.all.find? (fun r => !l.any (·.1 == r.filename)) with
    | some r => rw [hfind] at h; simp at h
    | none =>
      rw [hfind] at h
      simp only at h
      rcases hn with rfl | ⟨r, hr, rfl⟩
      · by_cases hm : l.any (·.1 == manifestName) = true
        · exact (any_fst_iff l _).1 hm
        · rw [if_neg hm] at h; simp at h
      · have := List.find?_eq_none.1 hfind r hr
        simp only [Bool.not_eq_true', Bool.not_eq_false] at this
        exact (any_fst_iff l _).1 (by simpa using this)
  · intro h
    have hfind : Role.all.find? (fun r => !l.any (·.1 == r.filename)) = none := by
      rw [List.find?_eq_none]
      intro r hr
      have := (any_fst_iff l r.filename).2
        (h r.filename (by rw [hnames]; exact List.mem_cons_of_mem _ (List.mem_map.2 ⟨r, hr, rfl⟩)))
      simp [this]
    rw [hfind]
    have : l.any (·.1 == manifestName) = true :=
      (any_fst_iff l _).2 (h manifestName (by rw [hnames]; exact List.mem_cons_self))
    simp [this]

/-- The roster check accepts exactly the listings of the nine named regular files:
nothing else in the directory, no entry that is a link, a directory or anything but a
file, and none of the nine missing. -/
theorem checkRoster_ok_iff (l : List (String × Kind)) :
    checkRoster l = .ok () ↔
      (∀ e ∈ l, e.1 ∈ rosterNames ∧ e.2 = Kind.file) ∧ (∀ n ∈ rosterNames, ∃ e ∈ l, e.1 = n) := by
  unfold checkRoster
  cases ho : rosterOffence l with
  | some e =>
    constructor
    · intro h; cases h
    · rintro ⟨hall, _⟩
      have := (rosterOffence_none_iff l).2 hall
      rw [ho] at this; cases this
  | none =>
    have hall := (rosterOffence_none_iff l).1 ho
    cases hg : rosterGap l with
    | some e =>
      constructor
      · intro h; cases h
      · rintro ⟨_, hn⟩
        have := (rosterGap_none_iff l).2 hn
        rw [hg] at this; cases this
    | none =>
      exact ⟨fun _ => ⟨hall, (rosterGap_none_iff l).1 hg⟩, fun _ => rfl⟩

end Roster


section Entries

theorem entryError_none (e : Entry) (h : entryError e = none) :
    e.path = e.role.filename ∧ e.format = e.role.format ∧ isCanonicalDecimal e.length = true ∧
      decimalValue e.length ≤ e.role.limit := by
  unfold entryError at h
  split at h
  · simp at h
  split at h
  · simp at h
  split at h
  · simp at h
  split at h
  · simp at h
  split at h
  · simp at h
  rename_i c1 c2 c3 c4 c5
  refine ⟨by simpa using c1, by simpa using c2, by simpa using c3, by omega⟩

theorem checkEntries_ok (es : List Entry) :
    ∀ (seen : List Role) (total t : Nat), checkEntries seen total es = .ok t →
      (∀ e ∈ es, entryError e = none) ∧ (∀ e ∈ es, e.role ∉ seen) ∧ (es.map (·.role)).Nodup ∧
        t = total + (es.map (fun e => decimalValue e.length)).sum := by
  induction es with
  | nil =>
    intro seen total t h
    simp [checkEntries] at h
    simp [h]
  | cons en rest ih =>
    intro seen total t h
    unfold checkEntries at h
    by_cases hs : seen.contains en.role = true
    · have hs' : en.role ∈ seen := by simpa using hs
      simp [hs'] at h
    have hs' : en.role ∉ seen := by simpa using hs
    rw [if_neg hs] at h
    cases he : entryError en with
    | some e => simp [he] at h
    | none =>
      simp only [he] at h
      by_cases ho : total + decimalValue en.length ≥ 2 ^ 64
      · simp [ho] at h
      simp only [ho, if_false] at h
      obtain ⟨a, b, c, d⟩ := ih (en.role :: seen) _ t h
      have hnot : en.role ∉ seen := hs'
      refine ⟨?_, ?_, ?_, ?_⟩
      · intro e hmem
        rcases List.mem_cons.1 hmem with rfl | hmem
        · exact he
        · exact a e hmem
      · intro e hmem
        rcases List.mem_cons.1 hmem with rfl | hmem
        · exact hnot
        · have := b e hmem
          simp at this
          exact this.2
      · simp only [List.map_cons, List.nodup_cons]
        refine ⟨?_, c⟩
        intro hmem
        obtain ⟨e, hme, heq⟩ := List.mem_map.1 hmem
        have := b e hme
        simp at this
        exact this.1 heq
      · simp only [List.map_cons, List.sum_cons]
        omega

/-- Acceptance of a core means: entries are exactly the eight roles in order, each with
its role's path and format, a canonical decimal length within the role's limit, and the
declared lengths together within the total limit. -/
theorem validateCore_ok (m : Manifest) (h : validateCore m = .ok ()) :
    m.entries.map (·.role) = Role.all ∧
    (∀ e ∈ m.entries, e.path = e.role.filename ∧ e.format = e.role.format ∧
        isCanonicalDecimal e.length = true ∧ decimalValue e.length ≤ e.role.limit) ∧
    (m.entries.map (fun e => decimalValue e.length)).sum ≤ maxTotalBytes ∧
    engineError m.engine = none := by
  unfold validateCore at h
  split at h
  · simp at h
  rename_i heng
  split at h
  · simp at h
  rename_i total hce
  split at h
  · simp at h
  rename_i hmax
  split at h
  · simp at h
  split at h
  · simp at h
  rename_i hord
  obtain ⟨a, _, _, d⟩ := checkEntries_ok m.entries [] 0 total hce
  refine ⟨by simpa using hord, fun e he => entryError_none e (a e he), by omega, heng⟩

end Entries

section Payloads

/-- For any digest function: the bytes handed on are those of a regular file of the
declared length whose digest, under that function, is the declared one. Nothing is assumed
of the function; equal digests are not read as equal contents. -/
theorem readPayloadWith_ok (H : ByteArray → String) (s : Snapshot) (en : Entry) (b : ByteArray)
    (h : readPayloadWith H s en = .ok b) :
    ∃ size, s.obs en.role.filename = .regular size b ∧ b.size = decimalValue en.length ∧
      H b = en.digest := by
  unfold readPayloadWith at h
  split at h
  · simp at h
  · simp at h
  · rename_i size bytes hobs
    split at h
    · simp at h
    split at h
    · simp at h
    split at h
    · simp at h
    rename_i c1 c2 c3
    cases h
    exact ⟨size, hobs, by simpa using c2, by simpa using c3⟩

theorem readPayload_ok (s : Snapshot) (en : Entry) (b : ByteArray)
    (h : readPayload s en = .ok b) :
    ∃ size, s.obs en.role.filename = .regular size b ∧ b.size = decimalValue en.length ∧
      hex b = en.digest :=
  readPayloadWith_ok hex s en b h

theorem readPayloads_ok (s : Snapshot) (es : List Entry) (ps : List (Role × ByteArray))
    (hnd : (es.map (·.role)).Nodup) (h : readPayloads s es = .ok ps) :
    ∀ e ∈ es, ∃ b size, ps.lookup e.role = some b ∧ s.obs e.role.filename = .regular size b ∧
      b.size = decimalValue e.length ∧ hex b = e.digest := by
  induction es generalizing ps with
  | nil => intro e he; simp at he
  | cons en rest ih =>
    unfold readPayloads at h
    cases hp : readPayload s en with
    | error _ => simp [hp, bind, Except.bind] at h
    | ok b =>
      cases hr : readPayloads s rest with
      | error _ => simp [hp, hr, bind, Except.bind] at h
      | ok more =>
        simp [hp, hr, bind, Except.bind, pure, Except.pure] at h
        subst h
        have hnd' : (rest.map (·.role)).Nodup := (List.nodup_cons.1 hnd).2
        have hne : en.role ∉ rest.map (·.role) := (List.nodup_cons.1 hnd).1
        have hall := ih more hnd' hr
        intro e he
        rcases List.mem_cons.1 he with rfl | he
        · obtain ⟨size, h1, h2, h3⟩ := readPayload_ok s e b hp
          exact ⟨b, size, by simp [List.lookup], h1, h2, h3⟩
        · obtain ⟨b', size, hl, h1, h2, h3⟩ := hall e he
          have hne' : e.role ≠ en.role := fun heq =>
            hne (List.mem_map.2 ⟨e, he, heq⟩)
          exact ⟨b', size, by simp only [List.lookup]; rw [beq_false_of_ne hne']; exact hl, h1, h2, h3⟩

/-- The directory model has no alternate source for a declared payload. If any listed
role is absent from the snapshot, reading the complete payload list cannot succeed. -/
theorem readPayloads_missing_file_refuses (s : Snapshot) (es : List Entry) (ps : List (Role × ByteArray))
    (en : Entry) (hnd : (es.map (·.role)).Nodup) (hmem : en ∈ es)
    (hmissing : s.obs en.role.filename = .missing) :
    readPayloads s es ≠ .ok ps := by
  intro hread
  obtain ⟨_, _, _, hfile, _, _⟩ := readPayloads_ok s es ps hnd hread en hmem
  rw [hmissing] at hfile
  cases hfile

end Payloads


section Verdict

/-- The bytes a later stage reads for a role: the retained payload. -/
def retainedBytes (ps : List (Role × ByteArray)) (r : Role) : ByteArray :=
  (ps.lookup r).getD ByteArray.empty

/-- Decoding and verdict read the retained list and the manifest bytes read: the documents
are parsed from the retained payloads, the frames are framed from them, the manifest digest
is the digest of the manifest bytes, and the manifest is the one parsed from them. -/
theorem afterPayloads_ok (m : Manifest) (mb : ByteArray) (ps : List (Role × ByteArray)) (a : Accepted)
    (h : afterPayloads m mb ps = .ok a) :
    a.manifest = m ∧ a.retained = ps ∧ a.manifestDigest = hex mb ∧ a.manifestBytes = mb ∧
    parseInputs (retainedBytes ps .buildInputs) = .ok a.inputs ∧
    parseCalibration (retainedBytes ps .effectiveCalibration) = .ok a.calibration ∧
    a.frames = framesOf (retainedBytes ps) := by
  unfold afterPayloads at h
  dsimp only at h
  simp only [retainedBytes]
  cases hi : parseInputs ((List.lookup Role.buildInputs ps).getD ByteArray.empty) with
  | error e => simp [hi] at h
  | ok inp =>
    cases hc : parseCalibration ((List.lookup Role.effectiveCalibration ps).getD ByteArray.empty) with
    | error e => simp [hi, hc] at h
    | ok cal =>
      cases hr : recipeDigest inp with
      | error e => simp [hi, hc, hr] at h
      | ok rec =>
        simp only [hi, hc, hr] at h
        split at h
        · simp at h
        split at h
        · simp at h
        split at h
        · simp at h
        split at h
        · simp at h
        split at h
        · simp at h
        cases h
        exact ⟨rfl, rfl, rfl, rfl, rfl, rfl, rfl⟩

/-- What an accepted snapshot looks like. The manifest is the format the reader knows
and its identifier is the digest of its core; the directory is exactly the roster; and
every payload the later stages use is the retained bytes of a regular file of the
declared length whose digest is the declared one. -/
theorem inspect_accepted (s : Snapshot) (a : Accepted) (h : inspect s = .ok a) :
    a.manifest.format = releaseFormat ∧
    validateCore a.manifest = .ok () ∧
    releaseId a.manifest = .ok a.manifest.id ∧
    (∃ l, s.listing = some l ∧ checkRoster l = .ok ()) ∧
    (∀ e ∈ a.manifest.entries, ∃ b size, a.retained.lookup e.role = some b ∧
      s.obs e.role.filename = .regular size b ∧ b.size = decimalValue e.length ∧ hex b = e.digest) := by
  unfold inspect at h
  split at h
  · simp at h
  rename_i mb _
  split at h
  · simp at h
  rename_i m _
  split at h
  · simp at h
  rename_i hv
  split at h
  · simp at h
  rename_i l hl
  split at h
  · simp at h
  rename_i hr
  split at h
  · simp at h
  rename_i ps hps
  obtain ⟨hm, hret, _, _, _, _, _⟩ := afterPayloads_ok m mb ps a h
  rw [hm, hret]
  -- the manifest passed `validateManifest`: its format, core and identifier
  have hv' : validateManifest m = .ok () := by assumption
  unfold validateManifest at hv'
  split at hv'
  · simp at hv'
  rename_i hf
  cases hc : validateCore m with
  | error _ => rw [hc] at hv'; simp at hv'
  | ok u =>
    rw [hc] at hv'
    simp only at hv'
    cases hid : releaseId m with
    | error _ => rw [hid] at hv'; simp at hv'
    | ok id =>
      rw [hid] at hv'
      simp only at hv'
      split at hv'
      · simp at hv'
      rename_i hne
      have hideq : id = m.id := by simpa using hne
      have hu : u = () := rfl
      subst hu
      refine ⟨by simpa using hf, rfl, by rw [hideq], ⟨l, hl, hr⟩, ?_⟩
      obtain ⟨hroles, _, _, _⟩ := validateCore_ok m hc
      have hnd : (m.entries.map (·.role)).Nodup := by
        rw [hroles]; decide
      exact readPayloads_ok s m.entries ps hnd hps

end Verdict


section Compatibility

/-- Execution requires the complete descriptor to equal the host's, field by field. -/
theorem executes_requires_full_descriptor (r h : Engine) (e : executes r h = true) :
    r.contract = h.contract ∧ r.semantics = h.semantics ∧ r.features = h.features ∧ r.time = h.time := by
  have : r = h := by simpa [executes] using e
  subst this
  exact ⟨rfl, rfl, rfl, rfl⟩

theorem executes_iff (r h : Engine) : executes r h = true ↔ r = h := by
  simp [executes]

/-- Format equality is not approval: two descriptors with the same contract and time
contract that name different engine sources do not execute each other's releases. -/
theorem format_equality_insufficient :
    ∃ r h : Engine, r.contract = h.contract ∧ r.time = h.time ∧ executes r h = false :=
  ⟨⟨1, "a", [], timeContract⟩, ⟨1, "b", [], timeContract⟩, rfl, rfl, by decide⟩

end Compatibility

section Hashing

/-- A digest function, abstract. The model never uses a digest to conclude that two
byte strings are equal; where a content equality would be needed it has to be assumed,
by name, as `CollisionResistantOn`. -/
structure Hash where
  digest : ByteArray → String

def Hash.CollisionResistantOn (H : Hash) (candidates : List ByteArray) : Prop :=
  ∀ a ∈ candidates, ∀ b ∈ candidates, H.digest a = H.digest b → a = b

/-- Equal digests do not give equal contents without the assumption. -/
theorem digest_equality_is_not_content_equality :
    ∃ (H : Hash) (a b : ByteArray), a ≠ b ∧ H.digest a = H.digest b := by
  refine ⟨⟨fun _ => ""⟩, ByteArray.empty, ByteArray.mk #[0], ?_, rfl⟩
  intro h
  have h2 : (ByteArray.empty).size = (ByteArray.mk #[0]).size := congrArg ByteArray.size h
  exact absurd h2 (by decide)

end Hashing

section Decoding

/-- Every key of an accepted object is among the allowed ones: an unknown field is a
refusal, wherever it sits. -/
theorem closed_rejects_unknown (ms : List (String × JV)) (allowed : List String) (k : String)
    (hk : k ∈ ms.map (·.1)) (hn : k ∉ allowed) : closed (.obj ms) allowed = none := by
  obtain ⟨e, he, rfl⟩ := List.mem_map.1 hk
  have h : ¬ ms.all (fun x => allowed.contains x.1) = true := by
    intro hall
    have := List.all_eq_true.1 hall e he
    simp at this
    exact hn this
  show (if ms.all (fun x => allowed.contains x.1) = true then some ms else none) = none
  rw [if_neg h]

theorem closed_accepts_known (ms : List (String × JV)) (allowed : List String)
    (h : ∀ k ∈ ms.map (·.1), k ∈ allowed) : closed (.obj ms) allowed = some ms := by
  have hall : ms.all (fun x => allowed.contains x.1) = true := by
    apply List.all_eq_true.2
    intro e he
    have := h e.1 (List.mem_map.2 ⟨e, he, rfl⟩)
    simpa using this
  show (if ms.all (fun x => allowed.contains x.1) = true then some ms else none) = some ms
  rw [if_pos hall]

/-- An integer field accepts the integers of its width and nothing else: not a string,
not a negative number, not a value at or above the bound. -/
theorem uint_domain (bound n : Nat) (v : JV) :
    uint bound v = some n ↔ v = JV.int n ∧ n < bound := by
  cases v <;> simp [uint]
  rename_i m
  constructor
  · rintro ⟨⟨h0, h1⟩, rfl⟩; simp [Int.toNat_of_nonneg h0]; omega
  · rintro ⟨rfl, h⟩; simp; omega

end Decoding


section Witnesses

/-- The roster check is satisfiable: the nine names as regular files are accepted. -/
theorem roster_witness : checkRoster (rosterNames.map fun n => (n, Kind.file)) = .ok () := by
  rw [checkRoster_ok_iff]
  refine ⟨?_, ?_⟩
  · intro e he
    obtain ⟨n, hn, rfl⟩ := List.mem_map.1 he
    exact ⟨hn, rfl⟩
  · intro n hn
    exact ⟨(n, Kind.file), List.mem_map.2 ⟨n, hn, rfl⟩, rfl⟩

/-- A core with the eight roles in order, empty payloads and the engine of this profile is
accepted: the acceptance statement is not vacuous. -/
theorem core_witness :
    validateCore
      { format := 1, id := "", recipe := "",
        engine := ⟨1, "", [], timeContract⟩,
        entries := Role.all.map fun r => ⟨r, r.filename, "0", "", r.format⟩ } = .ok () := by
  have h0 : decimalValue "0" = 0 := by decide
  simp [h0, validateCore, engineError, checkEntries, entryError, isCanonicalDecimal, Role.all, Role.filename,
    Role.format, Role.limit, Role.isJson, engineContractVersion, timeContract, maxTotalBytes,
    maxJsonBytes, maxPackBytes, maxManifestBytes, Role.ofToken?]

/-- A minimal release built for the purpose: eight empty payloads under the engine of this
profile, the nine named regular files, and a two-location world graph. A closed instance:
the three validators accept it, by kernel evaluation. -/
theorem minimal_release_instance :
    validateCore
      { format := 1, id := "", recipe := "",
        engine := ⟨1, "", [], timeContract⟩,
        entries := Role.all.map fun r => ⟨r, r.filename, "0", "", r.format⟩ } = .ok () ∧
    checkRoster (rosterNames.map fun n => (n, Kind.file)) = .ok () ∧
    Body.graphFault { locations := [⟨0, 1, 5, none⟩, ⟨1, 1, 5, some 0⟩], edges := [⟨0, 0, 1⟩, ⟨1, 1, 0⟩] }
      = none :=
  ⟨core_witness, roster_witness, by decide⟩

end Witnesses


section Uses

theorem filename_injective : ∀ r s : Role, r.filename = s.filename → r = s := by
  intro r s
  cases r <;> cases s <;> first | (intro _; rfl) | (intro h; exact absurd h (by decide))

/-- The archival copy: the manifest bytes as read and each retained payload under its name. -/
def archive (a : Accepted) : List (String × ByteArray) :=
  (manifestName, a.manifestBytes) :: a.retained.map fun p => (p.1.filename, p.2)

theorem lookup_filename (ps : List (Role × ByteArray)) (r : Role) :
    (ps.map fun p => (p.1.filename, p.2)).lookup r.filename = ps.lookup r := by
  induction ps with
  | nil => rfl
  | cons p ps ih =>
    obtain ⟨q, b⟩ := p
    simp only [List.map, List.lookup]
    by_cases h : r = q
    · subst h; simp
    · have h' : (r.filename == q.filename) = false := by
        simp only [beq_eq_false_iff_ne, ne_eq]
        intro e; exact h (filename_injective _ _ e)
      have h'' : (r == q) = false := by simpa using h
      rw [h', h'']; exact ih

theorem filename_ne_manifest (r : Role) : (r.filename == manifestName) = false := by
  cases r <;> decide

theorem inspect_ok_parts (s : Snapshot) (a : Accepted) (h : inspect s = .ok a) :
    ∃ m mb ps, afterPayloads m mb ps = .ok a ∧ readPayloads s m.entries = .ok ps ∧
      validateManifest m = .ok () := by
  unfold inspect at h
  split at h
  · simp at h
  split at h
  · simp at h
  rename_i m _
  split at h
  · simp at h
  rename_i hv
  split at h
  · simp at h
  split at h
  · simp at h
  split at h
  · simp at h
  rename_i mb' m' u' ps hps
  exact ⟨_, _, ps, h, hps, by assumption⟩

set_option maxHeartbeats 2000000 in
/-- One read, every use: an accepted release's documents are parsed from, its frames are
framed from, its execution requirement is read from, and its archival copy is written from
the retained payloads; and each retained payload is the verified one (a regular file of
the declared length with the declared digest). The manifest digest is the digest of the
manifest bytes the archive writes back. -/
theorem inspect_uses_one_read (s : Snapshot) (a : Accepted) (h : inspect s = .ok a) :
    parseInputs (retainedBytes a.retained .buildInputs) = .ok a.inputs ∧
    parseCalibration (retainedBytes a.retained .effectiveCalibration) = .ok a.calibration ∧
    a.frames = framesOf (retainedBytes a.retained) ∧
    (∀ e ∈ a.manifest.entries, ∃ size,
      s.obs e.role.filename = .regular size (retainedBytes a.retained e.role) ∧
      hex (retainedBytes a.retained e.role) = e.digest ∧
      (archive a).lookup e.role.filename = some (retainedBytes a.retained e.role)) ∧
    (archive a).lookup manifestName = some a.manifestBytes ∧ hex a.manifestBytes = a.manifestDigest := by
  obtain ⟨m, mb, ps, hap, hps, hv⟩ := inspect_ok_parts s a h
  obtain ⟨hm, hret, hdig, hmb, hi, hc, hf⟩ := afterPayloads_ok m mb ps a hap
  have hall := (inspect_accepted s a h).2.2.2.2
  subst hret
  have hdig' : hex a.manifestBytes = a.manifestDigest := by rw [hmb]; exact hdig.symm
  refine ⟨hi, hc, hf, ?_, ?_, hdig'⟩
  · intro e he
    obtain ⟨b, size, hl, hobs, _, hh⟩ := hall e he
    have hb : retainedBytes a.retained e.role = b := by
      unfold retainedBytes; rw [hl]; rfl
    refine ⟨size, by rw [hb]; exact hobs, by rw [hb]; exact hh, ?_⟩
    have key := lookup_filename a.retained e.role
    have hne' := filename_ne_manifest e.role
    unfold archive
    simp only [List.lookup, hne']
    rw [key, hl, hb]
  · simp [archive, List.lookup]

end Uses


section Load

theorem engineError_none (e : Engine) (h : engineError e = none) :
    e.contract = engineContractVersion ∧ e.time = timeContract := by
  unfold engineError at h
  split at h
  · simp at h
  rename_i h1
  simp only [Bool.or_eq_true, bne_iff_ne, ne_eq, not_or] at h1
  exact ⟨Classical.not_not.1 h1.1, Classical.not_not.1 h1.2⟩

/-- Loading is inspection, then execution against the host's descriptor. A release that
inspects is not thereby loaded. -/
def load (host : Engine) (s : Snapshot) : Except Err Accepted :=
  match inspect s with
  | .error e => .error e
  | .ok a => if executes a.manifest.engine host then .ok a else .error .engineMismatch

theorem load_ok_iff (host : Engine) (s : Snapshot) (a : Accepted) :
    load host s = .ok a ↔ inspect s = .ok a ∧ a.manifest.engine = host := by
  unfold load
  cases hi : inspect s with
  | error e => simp
  | ok b =>
    by_cases hx : executes b.manifest.engine host = true
    · have : b.manifest.engine = host := (executes_iff _ _).1 hx
      simp only [hx, if_true, Except.ok.injEq]
      constructor
      · intro h; subst h; exact ⟨rfl, this⟩
      · rintro ⟨h, _⟩; exact h
    · have hne : b.manifest.engine ≠ host := fun e => hx ((executes_iff _ _).2 e)
      simp only [hx, if_false]
      constructor
      · intro h; cases h
      · rintro ⟨h, h2⟩
        cases h
        exact absurd h2 hne

/-- Inspection is not approval: a release that inspects, whose requirement is not the
host's descriptor, is refused by `load` with the engine mismatch, and still inspects. -/
theorem inspected_is_not_approved (host : Engine) (s : Snapshot) (a : Accepted)
    (h : inspect s = .ok a) (hne : a.manifest.engine ≠ host) :
    load host s = .error .engineMismatch ∧ inspect s = .ok a := by
  refine ⟨?_, h⟩
  unfold load
  rw [h]
  have : executes a.manifest.engine host = false := by
    cases hx : executes a.manifest.engine host
    · rfl
    · exact absurd ((executes_iff _ _).1 hx) hne
  simp [this]

/-- What loading requires of the host: the contract and time contract the loader knows,
and the engine source and causal features the release names. Together with inspection's own
checks of the release (its content bindings), these are the whole approval. -/
theorem load_requires_exact_compatibility (host : Engine) (s : Snapshot) (a : Accepted)
    (h : load host s = .ok a) :
    host.contract = engineContractVersion ∧ host.time = timeContract ∧
      host.semantics = a.manifest.engine.semantics ∧ host.features = a.manifest.engine.features := by
  obtain ⟨hi, heq⟩ := (load_ok_iff host s a).1 h
  obtain ⟨_, hcore, _, _, _⟩ := inspect_accepted s a hi
  obtain ⟨_, _, _, hen⟩ := validateCore_ok a.manifest hcore
  obtain ⟨c, t⟩ := engineError_none _ hen
  subst heq
  exact ⟨c, t, rfl, rfl⟩

end Load

end Aincrad.Content
