import Aincrad.Content.Pack

/-!
Release acceptance as the loader orders it, over a snapshot of the directory.

The stages, in the order the loader meets them: the root, the manifest (bounded, parsed,
validated), the exact roster, each payload (length, digest), the two JSON documents, the
recipe digest, the pack headers, the links the headers state, and the metadata the
documents state about one another. Stages that need the body of a pack are not decided
here: a release this function accepts is accepted *as framed*, and `Accepted.beyond`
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

private def isCanonicalDecimal (s : String) : Bool :=
  !s.isEmpty && s.all Char.isDigit && !(s.length > 1 && s.startsWith "0")

/-- `ReleaseCore::validate`: the checks in the loader's order. -/
def validateCore (m : Manifest) : Except Err Unit := do
  let e := m.engine
  if e.contract != engineContractVersion || e.time != timeContract then throw (invalid "engine-contract")
  let sortedUnique := (e.features.zip (e.features.drop 1)).all fun (a, b) => decide (a < b)
  if !sortedUnique || e.features.any String.isEmpty then throw (invalid "causal-features")
  let mut seen : List Role := []
  let mut total := 0
  for en in m.entries do
    if seen.contains en.role then throw .duplicateRole
    seen := en.role :: seen
    if en.path != en.role.filename then throw .unsafePath
    if en.format != en.role.format then throw (.unsupportedPackFormat en.role)
    unless isCanonicalDecimal en.length do throw (invalid "length-not-canonical")
    let n := en.length.toNat!
    if n ≥ 2 ^ 64 then throw (invalid "length-exceeds-u64")
    if n > en.role.limit then throw (.inputLimitExceeded (some en.role))
    total := total + n
    if total ≥ 2 ^ 64 then throw (.inputLimitExceeded none)
  if total > maxTotalBytes then throw (.inputLimitExceeded none)
  for r in Role.all do
    unless seen.contains r do throw (.missingPayload r)
  if m.entries.map (·.role) != Role.all then throw (invalid "entry-order")

/-- The release identifier: the digest of the core's canonical text under its domain. -/
def releaseId (m : Manifest) : Except Err String :=
  match canonical (coreJV m) with
  | some b => .ok (hex (releaseDomain ++ b))
  | none => .error (invalid "canonical-integers")

def validateManifest (m : Manifest) : Except Err Unit := do
  if m.format != releaseFormat then throw .unsupportedReleaseFormat
  validateCore m
  let id ← releaseId m
  if id != m.id then throw .releaseIdentityMismatch

/-- `check_roster`: the first offending entry in listing order, then a missing file. -/
def checkRoster (listing : List (String × Kind)) : Except Err Unit := do
  for (name, kind) in listing do
    unless rosterNames.contains name do throw .unexpectedPayload
    unless kind == .file do throw .unsafePath
  for r in Role.all do
    unless listing.any (·.1 == r.filename) do throw (.missingPayload r)
  unless listing.any (·.1 == manifestName) do throw (invalid "release-json-missing")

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
    let n : Int := b.toNat!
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
    | some (p, idx) => !p.isEmpty && isCanonicalDecimal idx && idx.toNat! < 2 ^ 32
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
  inputs : Inputs
  recipe : String
  calibration : Calibration
  frames : List Pack.Frame
  /-- Facts the verdict does not cover, by name. -/
  beyond : List String

/-- Names of what an accepted frame leaves undecided. -/
def beyondFraming : List String :=
  ["calibration.identity-bytes", "calibration.players-floors", "packs.body", "profile.controls"]

private def parseDoc (payload : String) (b : ByteArray) : Except Err JV :=
  match Json.parse b with
  | .ok v => .ok v
  | .error .syntax => .error (.invalidJson payload)
  | .error (.duplicate _) => .error (.duplicateField payload)

private def manifestPayload : String := "manifest"

/-- The retained bytes of a payload the manifest declares: `read_payload`. -/
private def readPayload (s : Snapshot) (en : Entry) : Except Err ByteArray := do
  let declared := en.length.toNat!
  match s.obs en.role.filename with
  | .missing => throw (.missingPayload en.role)
  | .irregular _ => throw .unsafePath
  | .regular size bytes =>
    if size > declared then throw (.lengthMismatch en.role)
    if bytes.size != declared then throw (.lengthMismatch en.role)
    if hex bytes != en.digest then throw (.digestMismatch en.role)
    pure bytes

/-- The loader on a snapshot. Equal verdicts for a release the production loader
accepts; for a release whose refusal needs a pack body, an acceptance with `beyond`. -/
def inspect (s : Snapshot) : Except Err Accepted := do
  match s.root with
  | none => throw .io
  | some k => unless k == .dir do throw .unsafePath
  let manifestBytes ← match s.obs manifestName with
    | .missing => throw .io
    | .irregular _ => throw .unsafePath
    | .regular size bytes =>
      if size > maxManifestBytes then throw (.inputLimitExceeded none)
      pure bytes
  let m ← match decodeManifest (← parseDoc manifestPayload manifestBytes) with
    | some m => pure m
    | none => throw (.invalidJson manifestPayload)
  validateManifest m
  match s.listing with
  | none => throw .io
  | some l => checkRoster l
  let mut payloads : List (Role × ByteArray) := []
  for en in m.entries do
    payloads := payloads ++ [(en.role, ← readPayload s en)]
  let bytesOf (r : Role) : ByteArray := (payloads.lookup r).getD ByteArray.empty
  let inputs ← match decodeInputs (← parseDoc "build-inputs" (bytesOf .buildInputs)) with
    | some i => pure i
    | none => throw (.invalidJson "build-inputs")
  let cal ← match decodeCalibration (← parseDoc "effective-calibration" (bytesOf .effectiveCalibration)) with
    | some c => pure c
    | none => throw (.invalidJson "effective-calibration")
  let recipe ← recipeDigest inputs
  if recipe != m.recipe then throw (invalid "recipe-digest")
  -- Pack headers, in decode order.
  for r in Role.packs do
    if let some e := Pack.headerError r (bytesOf r) then throw e
  let frames := Role.packs.map fun r => Pack.frame r (bytesOf r)
  -- Links the headers state, under the assumption that retained bytes are the pack's
  -- canonical encoding (so a fingerprint is the digest of the retained bytes).
  let worldDigest := hex (bytesOf .world)
  let battleDigest := hex (bytesOf .battle)
  let fp (r : Role) : String := ((frames.find? (·.role == r)).bind (·.fingerprint)).getD ""
  let narrationBattle : String :=
    match (frames.find? (·.role == .narration)).bind (fun f => f.extra.lookup "battle_fingerprint") with
    | some (.str x) => x
    | _ => ""
  if narrationBattle != battleDigest then throw (.packLinkMismatch .narration)
  for r in [Role.story, .codex, .telling] do
    if fp r != worldDigest then throw (.packLinkMismatch r)
  -- Metadata the documents state about one another.
  validateInputs inputs
  validateCalibration cal
  if inputs.producer.semantics != m.engine.semantics || inputs.calibration != cal.digest then
    throw (invalid "recipe-identity")
  if cal.world != worldDigest || cal.battle != battleDigest then throw (invalid "report-packs")
  if inputs.players.any (· != cal.players) || inputs.floors.any (fun f => cal.floors.getLast? != some f) then
    throw (invalid "selection")
  pure { manifest := m, manifestDigest := hex manifestBytes, inputs, recipe, calibration := cal,
         frames, beyond := beyondFraming }

/-! ### Execution compatibility -/

/-- Execution requires the complete descriptor to equal the host's. Inspection never
asks: a release whose descriptor differs from the host's is inspected and not run. -/
def executes (required host : Engine) : Bool := required == host

end Aincrad.Content
