import Aincrad.Oracle.Registry
import Aincrad.Content.Release
import Aincrad.Content.Decode

/-!
The oracle side of the `release` domain: the independent reader of a retained release.

`init` reads the nine files of a release directory itself, through
`Aincrad.Content.inspect`, and answers either a refusal naming the loader's failure class
or the projection of what it read. It never calls the production loader. The directory is
named by a path relative to the evidence root and is read, not written.

The reader frames the six packs and decodes their leading fields; the bodies of the packs
and a few facts that need them are not decided (`unmodeled` in the projection). A release
that fails only there is accepted by this reader and refused by production.

Reading a directory is the one effect: `snapshotOf` is a function of the directory
contents at the moment it is called, which is the immutable-buffer assumption the format
document states for the filesystem.
-/

namespace Aincrad.Oracle.Ops.Release

open Aincrad.Content
open Aincrad.Content.Json (JV)

private def paramsSchema := "release.params/1"
private def stateSchema := "release/1"

/-! ### Reading the directory -/

private def kindOf : IO.FS.FileType → Kind
  | .file => .file
  | .dir => .dir
  | .symlink => .symlink
  | .other => .other

private def attempt (x : IO α) : BaseIO (Option α) := do
  match ← x.toBaseIO with
  | .ok a => pure (some a)
  | .error _ => pure none

/-- Files larger than any role's limit are not read: their size alone refuses them. -/
private def readBound : Nat := maxPackBytes

private def observe (p : System.FilePath) : BaseIO Obs := do
  match ← attempt p.symlinkMetadata with
  | none => pure .missing
  | some md =>
    if md.type != .file then pure (.irregular (kindOf md.type))
    else
      let size := md.byteSize.toNat
      if size > readBound then pure (.regular size ByteArray.empty)
      else
        match ← attempt (IO.FS.readBinFile p) with
        | some bytes => pure (.regular size bytes)
        | none => pure .missing

private def loadSnapshot (dir : String) : BaseIO Snapshot := do
  let root : System.FilePath := dir
  let rootKind ← attempt root.symlinkMetadata
  let listing ← match rootKind with
    | some md =>
      if md.type == .dir then
        match ← attempt root.readDir with
        | some ents =>
          let mut out : List (String × Kind) := []
          for e in ents do
            match ← attempt e.path.symlinkMetadata with
            | some m => out := out ++ [(e.fileName, kindOf m.type)]
            | none => out := out ++ [(e.fileName, .other)]
          pure (some out)
        | none => pure none
      else pure none
    | none => pure none
  let mut files : List (String × Obs) := []
  for name in rosterNames do
    files := files ++ [(name, ← observe (root / name))]
  pure { root := rootKind.map (kindOf ·.type), listing, files }

private instance : Inhabited Snapshot := ⟨{ root := none, listing := none, files := [] }⟩

private unsafe def snapshotImpl (dir : String) : Snapshot := unsafeBaseIO (loadSnapshot dir)

/-- The snapshot of a directory. Pure by the immutable-buffer assumption: the
directory is not written while a request is answered. -/
@[implemented_by snapshotImpl, noinline] private opaque snapshotOf (dir : String) : Snapshot

private unsafe def evidenceRootImpl (_ : Unit) : String :=
  match unsafeBaseIO (IO.getEnv "A2_EVIDENCE_ROOT") with
  | some r => r
  | none => ".work/evidence"

@[implemented_by evidenceRootImpl, noinline] private opaque evidenceRoot (u : Unit) : String

/-! ### Projection -/

private def sortedObj (ms : List (String × J)) : J :=
  .obj (ms.mergeSort fun a b => decide (a.1.toUTF8.toList ≤ b.1.toUTF8.toList))

private def num (n : Nat) : J := .num (toString n)
private def optJ (f : α → J) : Option α → J
  | none => .null
  | some a => f a

private partial def jv : JV → J
  | .null => .null
  | .bool b => .bool b
  | .int n => .num (toString n)
  | .str s => .str s
  | .arr xs => .arr (xs.map jv)
  | .obj ms => .obj (ms.map fun (k, v) => (k, jv v))

private def packJ (f : Pack.Frame) : J :=
  sortedObj [("body_bytes", num f.bodyBytes), ("extra", sortedObj (f.extra.map fun (k, v) => (k, jv v))),
    ("format", num f.format), ("header_fingerprint", optJ J.str f.fingerprint),
    ("lead", optJ (fun (field, n) => sortedObj [("count", .str (toString n)), ("field", .str field)]) f.lead),
    ("magic", .str f.magic), ("role", .str f.role.token)]

private def hexOf (s : String) : String := Blake3.hex s.toUTF8

/-- The projection of an accepted release. -/
def project (a : Accepted) : J :=
  let m := a.manifest
  let i := a.inputs
  let c := a.calibration
  sortedObj [
    ("build_inputs", sortedObj [
      ("calibration_digest", .str i.calibration),
      ("development_variant", .bool i.variant.isSome),
      ("floors", optJ num i.floors), ("format", num i.format),
      ("overlay_count", num i.overlays.length),
      ("overlay_source_count", num (i.overlays.foldl (fun n g => n + g.sources.length) 0)),
      ("players", optJ num i.players),
      ("producer", sortedObj [("dirty", .bool i.producer.dirty),
        ("producer_source_id", .str i.producer.producer),
        ("semantics_source_id", .str i.producer.semantics),
        ("source_commit_blake3", optJ (fun s => J.str (hexOf s)) i.producer.commit),
        ("toolchain_blake3", .str (hexOf i.producer.toolchain))]),
      ("recipe_digest", .str a.recipe), ("source_count", num i.sources.length)]),
    ("calibration", sortedObj [
      ("battle_fingerprint", .str c.battle), ("calibration_digest", .str c.digest),
      ("description_bytes", num c.description.utf8ByteSize),
      ("floors", .arr (c.floors.map num)), ("format", num c.format),
      ("identity_bytes", num (c.identityHex.length / 2)), ("players", num c.players),
      ("profile_digest", .str c.profileDigest), ("profile_format", num c.profile.format),
      ("profile_parent_digest", optJ J.str c.profile.parent),
      ("world_fingerprint", .str c.world)]),
    ("manifest", sortedObj [
      ("digest", .str a.manifestDigest),
      ("engine", sortedObj [("contract", num m.engine.contract),
        ("required_causal_features", .arr (m.engine.features.map fun f => J.str (hexOf f))),
        ("semantics_source_id", .str m.engine.semantics)]),
      ("entries", .arr (m.entries.map fun e => sortedObj [("blake3", .str e.digest),
        ("format_version", num e.format), ("length", .str e.length), ("path", .str e.path),
        ("role", .str e.role.token)])),
      ("origin_class", .str "authored"), ("recipe_digest", .str m.recipe),
      ("release_format", num m.format), ("release_id", .str m.id)]),
    ("packs", .arr (a.frames.map packJ)),
    ("schema", .str stateSchema),
    ("unmodeled", .arr (a.beyond.map J.str))]

/-! ### Reading a projection back -/

private def field? (j : J) (k : String) : Option J :=
  match j with
  | .obj ms => ms.lookup k
  | _ => none

private def str? : J → Option String
  | .str s => some s
  | _ => none

private def nat? : J → Option Nat
  | .num d => d.toNat?
  | _ => none

private def list? : J → Option (List J)
  | .arr xs => some xs
  | _ => none

private def at? (j : J) (path : List String) : Option J :=
  path.foldlM (fun acc k => field? acc k) j

/-- The projection rules a state must satisfy, by the first one violated. Each rule is
a fact the loader establishes before a release is accepted. -/
private def violation (s : J) : Option String := Id.run do
  let some entries := (at? s ["manifest", "entries"]).bind list? | return some "entries-roster"
  let roles := entries.map fun e => (field? e "role").bind str?
  if roles != Role.all.map fun r => some r.token then return some "entries-roster"
  for e in entries do
    let role := (field? e "role").bind str? |>.bind Role.ofToken?
    match role with
    | none => return some "entries-roster"
    | some r =>
      if (field? e "path").bind str? != some r.filename then return some "entries-roster"
      if (field? e "format_version").bind nat? != some r.format then return some "entries-roster"
      match (field? e "length").bind str? with
      | some l =>
        if l.isEmpty || !l.all Char.isDigit || (l.length > 1 && l.startsWith "0") then
          return some "entries-lengths"
        if decimalValue l > r.limit then return some "entries-lengths"
      | none => return some "entries-lengths"
  let lens := entries.map fun e => decimalValue (((field? e "length").bind str?).getD "0")
  if lens.foldl (· + ·) 0 > maxTotalBytes then return some "entries-lengths"
  let entry (r : Role) : Option J := entries.find? fun e => (field? e "role").bind str? == some r.token
  let digestOf (r : Role) : Option String := (entry r).bind fun e => (field? e "blake3").bind str?
  let lenOf (r : Role) : Option Nat := (entry r).bind fun e => ((field? e "length").bind str?).bind String.toNat?
  let some packs := (field? s "packs").bind list? | return some "frame-formats"
  for p in packs do
    let some r := (field? p "role").bind str? |>.bind Role.ofToken? | return some "frame-formats"
    if (field? p "format").bind nat? != some r.format then return some "frame-formats"
    if (field? p "magic").bind str? != some (Pack.magic r) then return some "frame-formats"
    if let some body := (field? p "body_bytes").bind nat? then
      if lenOf r != some (body + Pack.headerLen r) then return some "frame-formats"
    else return some "frame-formats"
    if Pack.hasFingerprint r then
      if (field? p "header_fingerprint").bind str? != digestOf .world then return some "links"
    if r == .narration then
      if (at? p ["extra", "battle_fingerprint"]).bind str? != digestOf .battle then return some "links"
  if (at? s ["calibration", "world_fingerprint"]).bind str? != digestOf .world then return some "links"
  if (at? s ["calibration", "battle_fingerprint"]).bind str? != digestOf .battle then return some "links"
  if (at? s ["calibration", "calibration_digest"]).bind str? !=
      (at? s ["build_inputs", "calibration_digest"]).bind str? then return some "identity"
  if (at? s ["manifest", "engine", "semantics_source_id"]).bind str? !=
      (at? s ["build_inputs", "producer", "semantics_source_id"]).bind str? then return some "identity"
  if (at? s ["manifest", "recipe_digest"]).bind str? != (at? s ["build_inputs", "recipe_digest"]).bind str? then
    return some "identity"
  return none

/-! ### The domain -/

private def isPathChar (c : Char) : Bool :=
  c.isAlphanum && c.toNat < 128 || c == '.' || c == '_' || c == '-' || c == '/'

/-- A reference to a release directory under the evidence root: relative, made of
ordinary components. -/
private def validReference (s : String) : Bool :=
  !s.isEmpty && s.utf8ByteSize ≤ 200 && s.all isPathChar && !s.startsWith "/" &&
    (s.splitOn "/").all fun c => !c.isEmpty && c != "." && c != ".."

private def unsupportedSchema (input : J) : Answer :=
  { input, result := .unsupported "schema-version", events := [], random := [], post := .null }

private def initOp (params : J) : P Answer := do
  let J.obj ms := params | throw .wrongType
  match ms.find? (·.1 == "schema") with
  | some (_, .str s) =>
    if s != paramsSchema then return unsupportedSchema params
    keysExact ms ["release", "schema"]
    let [(_, J.str ref), _] := ms | throw .wrongType
    unless validReference ref do throw .outOfRange
    match inspect (snapshotOf (evidenceRoot () ++ "/" ++ ref)) with
    | .error e =>
      return { input := params, result := .refused e.token, events := [], random := [], post := .null }
    | .ok a =>
      return { input := params, result := .applied (.obj []), events := [], random := [],
               post := project a }
  | _ => throw .wrongType

private def validateOp (state : J) : P ResultClass := do
  match (field? state "schema").bind str? with
  | some s =>
    if s != stateSchema then return .unsupported "schema-version"
    match violation state with
    | none => return .applied (.obj [])
    | some rule => return .refused rule
  | none => throw .wrongType

private def hostDescriptor (args : J) : P (Nat × List String × String × String) := do
  let J.obj ms := args | throw .wrongType
  keysExact ms ["host"]
  let [(_, J.obj h)] := ms | throw .wrongType
  keysExact h ["engine_contract_version", "required_causal_features", "semantics_source_id",
    "supported_time_contract"]
  let [(_, J.str c), (_, J.arr fs), (_, J.str sem), (_, J.str t)] := h | throw .wrongType
  let wellFormed := c == "0" || (!c.isEmpty && c.all Char.isDigit && !c.startsWith "0")
  unless wellFormed do throw .malformedNumber
  let some contract := c.toNat? | throw .malformedNumber
  if contract ≥ 2 ^ 64 then throw .outOfRange
  let feats ← fs.mapM fun f => match f with
    | J.str s => pure s
    | _ => throw .wrongType
  pure (contract, feats, sem, t)

private def stepOp (pre input : J) (_supply : List Nat) : P Answer := do
  let J.obj [(name, args)] := input | throw .wrongType
  let ok (body : J) : Answer :=
    { input, result := .applied body, events := [], random := [], post := pre }
  let some schema := (field? pre "schema").bind str? | throw .wrongType
  if schema != stateSchema then return unsupportedSchema input
  match name with
  | "execute" =>
    let (contract, feats, sem, time) ← hostDescriptor args
    let engine := at? pre ["manifest", "engine"]
    let same :=
      (engine.bind fun e => (field? e "contract").bind nat?) == some contract &&
      (engine.bind fun e => (field? e "semantics_source_id").bind str?) == some sem &&
      ((engine.bind fun e => (field? e "required_causal_features").bind list?).map (·.map encodeJ)) ==
        some (feats.map fun f => encodeJ (J.str (hexOf f))) && time == timeContract
    if same then return ok (.obj [])
    else return { input, result := .refused "engine-mismatch", events := [], random := [], post := pre }
  | "archive" =>
    let J.obj ms := args | throw .wrongType
    keysExact ms []
    let some entries := (at? pre ["manifest", "entries"]).bind list? | throw .wrongType
    let some digest := (at? pre ["manifest", "digest"]).bind str? | throw .wrongType
    let payloads := entries.map fun e => sortedObj [("blake3", (field? e "blake3").getD .null),
      ("role", (field? e "role").getD .null)]
    return ok (sortedObj [("manifest_digest", .str digest), ("payloads", .arr payloads)])
  | "attest" =>
    -- An attestation names the release it was made for by its identifier and the digest
    -- of its manifest bytes; it holds only for a release with both.
    let J.obj ms := args | throw .wrongType
    keysExact ms ["manifest_digest", "release_id"]
    let [(_, J.str d), (_, J.str id)] := ms | throw .wrongType
    let stateId := (at? pre ["manifest", "release_id"]).bind str?
    let stateDigest := (at? pre ["manifest", "digest"]).bind str?
    if stateId != some id then
      return { input, result := .refused "stale-release-id", events := [], random := [], post := pre }
    if stateDigest != some d then
      return { input, result := .refused "stale-manifest-digest", events := [], random := [], post := pre }
    return ok (.obj [])
  | "drift" =>
    let J.obj ms := args | throw .wrongType
    keysExact ms ["role"]
    let [(_, J.str r)] := ms | throw .wrongType
    unless (Role.ofToken? r).isSome do throw .wrongType
    return ok (.obj [])
  | "relocate" =>
    let J.obj ms := args | throw .wrongType
    keysExact ms []
    return ok (.obj [])
  | _ => throw .unknownOp

def domain : Domain :=
  { name := "release", init := initOp, validate := validateOp, step := stepOp }

/-! ### The decoder's accounting -/

open Aincrad.Content.Decode in
private def limitId : LimitKind → String
  | .containerItems => "container-items"
  | .totalItems => "total-items"
  | .stringBytes => "string-bytes"
  | .depth => "depth"

private def u64 (j : J) : P Nat := do
  let J.str s := j | throw .wrongType
  let wellFormed := s == "0" || (!s.isEmpty && s.all Char.isDigit && !s.startsWith "0")
  unless wellFormed do throw .malformedNumber
  let some n := s.toNat? | throw .malformedNumber
  if n ≥ 2 ^ 64 then throw .outOfRange
  pure n

open Aincrad.Content.Decode in
/-- A sequence of `elements` zero-size elements under two item limits and the loader's
string and depth limits. Elements beyond the first refused one cannot change the verdict
(a failure is final), so the stream is cut one element past the smaller limit. -/
private def decodeBudgetOp : OpEntry :=
  { name := "decode-budget"
    run := fun args => do
      let J.obj ms := args | throw .wrongType
      keysExact ms ["elements", "max_container", "max_total"]
      let [(_, e), (_, c), (_, t)] := ms | throw .wrongType
      let n ← u64 e
      let container ← u64 c
      let total ← u64 t
      let L : Aincrad.Content.Decode.Limits :=
        { Aincrad.Content.Decode.releaseLimits with container, total }
      let m := min n (min container total + 1)
      match Aincrad.Content.Decode.run L {} (Aincrad.Content.Decode.zeroSeq m) with
      | .ok st => return .applied (.obj [("items", .str (toString st.total))])
      | .error k => return .refused (limitId k) }

def entries : List OpEntry := [decodeBudgetOp]

end Aincrad.Oracle.Ops.Release
