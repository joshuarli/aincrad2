import Aincrad.Content.Decode
import Aincrad.Content.Release
import Aincrad.Content.Canon
import Aincrad.Content.Body

/-!
Deliberately weakened variants of the release model, each with a counterexample.

None of this is registered: it is here so that a weakened model is a recorded, checked
object and not a thought. Each section changes one thing in the model and shows an
input the registered statement refuses and the weakened model accepts. A registered
statement that a weakened variant also satisfied would not be saying what its contract
says.
-/

namespace Aincrad.Content.Weakened

open Aincrad.Content
open Aincrad.Content.Decode (Limits LimitKind Ev St)

/-! ### A decoder that does not charge an element until it has a size -/

/-- The decoder with the item charge removed: a zero-size element costs nothing. -/
def stepNoItems (L : Limits) (s : St) : Ev → Except LimitKind St
  | .item => .ok s
  | e => Decode.step L s e

def runNoItems (L : Limits) : St → List Ev → Except LimitKind St
  | s, [] => .ok s
  | s, e :: es => stepNoItems L s e >>= fun s' => runNoItems L s' es

/-- The registered statement `zero_size_sequence_refused` fails for it: a sequence of
three zero-size elements under a container limit of one is accepted. -/
theorem no_item_charge_accepts_oversized_zero_size_sequence :
    let L : Limits := ⟨1, 10, 100, 8⟩
    Decode.run L {} (Decode.zeroSeq 3) = .error .containerItems ∧
    (runNoItems L {} (Decode.zeroSeq 3)).isOk = true := by
  intro L
  refine ⟨?_, by decide⟩
  rw [Decode.zero_size_sequence_refused L (by decide) 3 (by decide) (by decide)]

/-! ### A decoder that charges after construction

Charging each item as the element completes lets a hostile count construct elements
before any limit is met: here modelled as a charge delayed by one event, so the
element's own calls run unchecked. -/

/-- With the charge after the element, a depth limit is not applied to the element: its
calls run first. The weakened decode accepts a value the real one refuses on depth. -/
def stepNoDepth (L : Limits) (s : St) : Ev → Except LimitKind St
  | .enter => .ok { s with depth := s.depth + 1 }
  | e => Decode.step L s e

def runNoDepth (L : Limits) : St → List Ev → Except LimitKind St
  | s, [] => .ok s
  | s, e :: es => stepNoDepth L s e >>= fun s' => runNoDepth L s' es

theorem no_depth_check_accepts_deep_nesting :
    let L : Limits := ⟨10, 10, 100, 3⟩
    Decode.run L {} (Decode.nest 4 []) = .error .depth ∧
    (runNoDepth L {} (Decode.nest 4 [])).isOk = true := by
  intro L
  refine ⟨?_, by decide⟩
  have := Decode.wrap_costs_depth_only L 4 0 0 0 [] (by decide)
  simpa [L] using this

/-! ### A roster that tolerates extra files -/

def rosterOffenceLenient : List (String × Kind) → Option Err
  | [] => none
  | (_, kind) :: rest => if kind != .file then some .unsafePath else rosterOffenceLenient rest

/-- The registered statement `checkRoster_ok_iff` refuses a tenth file; a roster that
only inspects kinds accepts it. -/
theorem lenient_roster_accepts_extra_file :
    let listing := (rosterNames.map fun n => (n, Kind.file)) ++ [("notes.txt", Kind.file)]
    rosterOffenceLenient listing = none ∧ checkRoster listing ≠ .ok () := by
  intro listing
  refine ⟨by decide, ?_⟩
  intro h
  have := (checkRoster_ok_iff listing).1 h
  obtain ⟨hall, _⟩ := this
  have := hall ("notes.txt", Kind.file) (by simp [listing])
  revert this
  decide

/-! ### Execution on format equality -/

def executesOnFormat (r h : Engine) : Bool := r.contract == h.contract && r.time == h.time

theorem format_only_compatibility_accepts_foreign_engine :
    let r : Engine := ⟨1, "a", [], timeContract⟩
    let h : Engine := ⟨1, "b", [], timeContract⟩
    executesOnFormat r h = true ∧ executes r h = false := by
  intro r h
  exact ⟨by decide, by decide⟩

/-! ### Object keys: last one wins -/

/-- A reader that keeps the last of a repeated key and reports nothing (integer values
for a decidable comparison). -/
def lastWins (seen : List (String × Int)) (kv : String × Int) : List (String × Int) :=
  seen.filter (·.1 != kv.1) ++ [kv]

/-- With a repeated key silently resolved, two different documents have one reading. The
registered `buildMembers_nodup` leaves no such room: it refuses the first. -/
theorem last_wins_hides_repeated_key :
    let a : List (String × Int) := [("k", 1), ("k", 2)]
    let b : List (String × Int) := [("k", 2)]
    a ≠ b ∧ a.foldl lastWins [] = b.foldl lastWins [] ∧
      (Json.buildMembers [] (a.map fun (k, v) => (k, Json.JV.int v))).isOk = false := by
  intro a b
  refine ⟨by decide, by decide, by decide⟩

/-! ### An object reader that ignores unknown fields -/

theorem open_object_accepts_unknown_field :
    closed (.obj [("release_format", .int 1), ("extra", .int 1)]) ["release_format"] = none := by
  apply closed_rejects_unknown _ _ "extra"
  · simp
  · simp


/-! ### Canonical text without a canonical order or integer domain -/

/-- Members written in the order given. -/
def encodeUnsortedObject (ms : List (String × Json.JV)) : Option (List Char) :=
  (Json.encodeMembers ms).map fun kvs =>
    '{' :: (Json.joinComma (kvs.map Json.renderPair) ++ ['}'])

/-- Writing members in insertion order gives two texts to one value: the registered
`encode_member_order_invariant` and `encode_eq_iff_norm_eq` fail for it. -/
theorem insertion_order_gives_two_texts :
    let a := [("a", Json.JV.int 1), ("b", Json.JV.int 2)]
    let b := [("b", Json.JV.int 2), ("a", Json.JV.int 1)]
    encodeUnsortedObject a ≠ encodeUnsortedObject b ∧
      Json.encode (.obj a) = Json.encode (.obj b) := by
  intro a b
  refine ⟨by decide, ?_⟩
  exact Canon.encode_member_order_invariant a b (List.Perm.swap _ _ _) (by decide)

/-- Code-point order of keys instead of UTF-16 order. -/
def keyLtCodePoint (a b : String) : Bool := decide (a.toList.map Char.toNat < b.toList.map Char.toNat)

/-- The two orders disagree on a supplementary-plane key against U+E000: a canonical form
sorted by code point has a different text from the one the release identities hash. -/
theorem code_point_order_disagrees :
    let hi := String.singleton (Char.ofNat 0x10000)
    let lo := String.singleton (Char.ofNat 0xE000)
    Json.keyLt hi lo = true ∧ keyLtCodePoint hi lo = false := by
  intro hi lo
  exact ⟨by decide, by decide⟩

/-- An encoder without the integer domain would write 2^53, which the registered
`encode_int_domain` refuses. -/
def encodeAnyInt : Json.JV → Option (List Char)
  | .int n => some (Json.encodeInt n)
  | _ => none

theorem unbounded_integers_are_written :
    (encodeAnyInt (.int (2 ^ 53))).isSome = true ∧ (Json.encode (.int (2 ^ 53))).isSome = false := by
  refine ⟨by decide, ?_⟩
  unfold Json.encode
  simp [Json.safeMax]

/-! ### A graph validator that does not look at edge endpoints -/

def graphFaultNoEndpoints (g : Body.Graph) : Option String :=
  if !Body.denseLocs 0 g.locations then some "location-ids-not-dense"
  else if !Body.denseEdges 0 g.edges then some "edge-ids-not-dense"
  else if !Body.levelsOrdered g.locations then some "level-range-inverted"
  else none

/-- An edge into a location that does not exist is accepted without the endpoint check;
the registered `graphFault_none` refuses it. -/
theorem no_endpoint_check_accepts_dangling_edge :
    let g : Body.Graph := { locations := [⟨0, 1, 5, none⟩], edges := [⟨0, 0, 3⟩] }
    graphFaultNoEndpoints g = none ∧ Body.graphFault g = some "edge-endpoint-out-of-range" := by
  intro g
  exact ⟨by decide, by decide⟩

/-- Identifiers need not be dense without that check: a location numbered 5 in a table of
one. -/
theorem no_density_check_accepts_sparse_ids :
    let g : Body.Graph := { locations := [⟨5, 1, 5, none⟩], edges := [] }
    Body.graphFault g = some "location-ids-not-dense" := by
  intro g
  decide

/-! ### Inspection that reads the files a second time -/

/-- Every declared payload, taken from a second snapshot with no check. -/
def rereadAll (used : Snapshot) : List Entry → List (Role × ByteArray)
  | [] => []
  | en :: rest =>
    match used.obs en.role.filename with
    | .regular _ b => (en.role, b) :: rereadAll used rest
    | _ => rereadAll used rest

/-- `inspect` with decoding, execution and archive reading a second look at the
directory: the verification is on `verified`, what is retained is read from `used`. -/
def inspectReread (verified used : Snapshot) : Except Err Accepted :=
  match inspect verified with
  | .error e => .error e
  | .ok a => afterPayloads a.manifest a.manifestBytes (rereadAll used a.manifest.entries)

/-- What `inspectReread` retains is whatever the second snapshot holds: the registered
`inspect_uses_one_read` (verified bytes retained) does not hold of it. -/
theorem reread_retains_the_second_read (verified used : Snapshot) (b : Accepted)
    (h : inspectReread verified used = .ok b) :
    b.retained = rereadAll used b.manifest.entries := by
  unfold inspectReread at h
  cases hi : inspect verified with
  | error e => simp [hi] at h
  | ok a =>
    simp only [hi] at h
    obtain ⟨hm, hret, _⟩ := afterPayloads_ok _ _ _ b h
    rw [hret, hm]

/-- With a digest function that only looks at length, two files of one length are
"the same": verified bytes and used bytes differ and the verification still passes. -/
theorem second_read_escapes_verification :
    let H : ByteArray → String := fun b => toString b.size
    let en : Entry := ⟨.world, "content.pack", "1", "1", 85⟩
    let first : Snapshot := ⟨some .dir, none, [("content.pack", .regular 1 (ByteArray.mk #[1]))]⟩
    let second : Snapshot := ⟨some .dir, none, [("content.pack", .regular 1 (ByteArray.mk #[2]))]⟩
    (readPayloadWith H first en).isOk = true ∧ (readPayloadWith H second en).isOk = true ∧
      ((readPayloadWith H first en).toOption ≠ (readPayloadWith H second en).toOption) := by
  intro H en first second
  have e1 : (readPayloadWith H first en).toOption = some (ByteArray.mk #[1]) := by decide
  have e2 : (readPayloadWith H second en).toOption = some (ByteArray.mk #[2]) := by decide
  refine ⟨by decide, by decide, ?_⟩
  rw [e1, e2]
  intro h
  have := congrArg (fun o => o.map fun b => b.data) h
  simp at this

/-- A load that checks only the contract and time contract executes a release for another
engine whenever inspection accepts it: the registered `load_requires_exact_compatibility`
refuses it. -/
def loadFormatOnly (host : Engine) (s : Snapshot) : Except Err Accepted :=
  match inspect s with
  | .error e => .error e
  | .ok a =>
    if a.manifest.engine.contract == host.contract && a.manifest.engine.time == host.time
    then .ok a else .error .engineMismatch

theorem format_only_load_runs_a_foreign_engine (host : Engine) (s : Snapshot) (a : Accepted)
    (h : inspect s = .ok a) (hc : a.manifest.engine.contract = host.contract)
    (ht : a.manifest.engine.time = host.time) (hs : a.manifest.engine.semantics ≠ host.semantics) :
    loadFormatOnly host s = .ok a ∧ load host s = .error .engineMismatch := by
  refine ⟨?_, ?_⟩
  · unfold loadFormatOnly; rw [h]; simp [hc, ht]
  · apply (inspected_is_not_approved host s a h _).1
    intro e; exact hs (by rw [e])

end Aincrad.Content.Weakened
