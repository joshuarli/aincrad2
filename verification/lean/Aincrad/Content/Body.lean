import Aincrad.Content.Layout

/-!
The world pack body as far as the reader decodes it: the location graph.

Decoded: the retired list (when empty), then everything up to the `locations` list is
skipped by layout (`Aincrad.Content.Layout`: meta, tuning, scoring, physics, population),
then every location and every edge is read for its identifier, level range and
references. Opaque: every later field of the pack (monsters, items, quests, ...), whose
framing is not read at all; so is the whole body when the retired list is not empty.

The validator states the structural facts of the graph: dense identifiers, every edge
endpoint a location, ordered level ranges. A decoded graph that passes is accepted as
well formed; one that fails is a refusal the loader makes as invalid runtime content.
-/

namespace Aincrad.Content.Body

open Layout

def env := Layout.env

structure Loc where
  id : Nat
  levelMin : Nat
  levelMax : Nat
  /-- The encounter table the location draws from, an index into a list not decoded here. -/
  table : Option Nat
  deriving Repr, DecidableEq

structure Edge where
  id : Nat
  src : Nat
  dst : Nat
  deriving Repr, DecidableEq

structure Graph where
  locations : List Loc
  edges : List Edge
  deriving Repr

def v16 (d : ByteArray) (p : Nat) : Option (Nat × Nat) := Pack.varint d p 16

private def readLoc (d : ByteArray) (p : Nat) : Option (Loc × Nat) := do
  let (id, p) ← v16 d p
  let p ← Ty.skip env d .str p
  let p ← Ty.skip env d (.enum [[], [], [], [], []]) p
  let p ← Ty.skip env d .bool p
  let (lo, p) ← v16 d p
  let (hi, p) ← v16 d p
  let p ← Ty.skip env d .bool p
  let p ← Ty.skip env d (.var 16) p
  let p ← Ty.skip env d (.var 16) p
  if p ≥ d.size then none
  let (table, p) ← match d.get! p with
    | 0 => some (none, p + 1)
    | 1 => (v16 d (p + 1)).map fun (t, q) => (some t, q)
    | _ => none
  let p ← Ty.skip env d (.var 16) p
  let p ← Ty.skip env d (.var 16) p
  let p ← Ty.skip env d (.var 16) p
  let p ← Ty.skip env d (.vec (.tup [.var 16, .var 16])) p
  let p ← Ty.skip env d .bool p
  pure ({ id, levelMin := lo, levelMax := hi, table }, p)

private def readEdge (d : ByteArray) (p : Nat) : Option (Edge × Nat) := do
  let (id, p) ← v16 d p
  let (src, p) ← v16 d p
  let (dst, p) ← v16 d p
  let p ← Ty.skip env d (.var 16) p
  let p ← Ty.skip env d .bool p
  let p ← Ty.skip env d (.var 16) p
  let p ← Ty.skip env d (.var 16) p
  let p ← Ty.skip env d (.enum [[], [.var 16], [.u8]]) p
  pure ({ id, src, dst }, p)

partial def readMany (read : ByteArray → Nat → Option (α × Nat)) (d : ByteArray) :
    Nat → Nat → List α → Option (List α × Nat)
  | 0, p, acc => some (acc.reverse, p)
  | n + 1, p, acc => do
    let (x, q) ← read d p
    readMany read d n q (x :: acc)

/-- A source file entry: its path and the digest in hex. -/
def readSource (d : ByteArray) (p : Nat) : Option ((String × String) × Nat) := do
  let (len, a, b) ← Pack.string d p
  let _ := len
  if b + 32 > d.size then none
  let path := String.fromUTF8? (d.extract a b)
  pure ((path.getD "", Blake3.toHex (d.extract b (b + 32))), b + 32)

/-- The body after the header, up to and including the edge list: the graph, the stamp
entry of the pack's source list (when present) and the position after the edges. -/
def readGraphAt (d : ByteArray) (at_ : Nat) : Option (Graph × Option String × Nat) := do
  let (retired, p) ← Pack.varint d at_ 64
  if retired != 0 then none
  -- meta: name, format, sources (path, digest)
  let p ← Ty.skip env d .str p
  let (_, p) ← Pack.varint d p 32
  let (ns, p) ← Pack.varint d p 64
  if ns > d.size then none
  let (srcs, p) ← readMany readSource d ns p []
  let stamp := (srcs.find? fun (path, _) => path == "@calibration/v1").map (·.2)
  let p ← Ty.skip env d TuningDef p
  let p ← Ty.skip env d AgentScoring p
  let p ← Ty.skip env d WorldPhysics p
  let p ← Ty.skip env d (.var 32) p
  let p ← Ty.skip env d (.var 16) p
  let p ← Ty.skip env d PopulationDef p
  let (nl, p) ← Pack.varint d p 64
  if nl > d.size then none
  let (locations, p) ← readMany readLoc d nl p []
  let (ne, p) ← Pack.varint d p 64
  if ne > d.size then none
  let (edges, p) ← readMany readEdge d ne p []
  pure ({ locations, edges }, stamp, p)

/-- What the reader makes of the world body: a graph, a framing fault in the part it
reads, or nothing when the body is opaque to it (a nonempty retired list). -/
inductive Read where
  | graph (g : Graph)
  | opaque
  | fault

def read (d : ByteArray) (at_ : Nat) : Read :=
  match Pack.varint d at_ 64 with
  | some (n, _) =>
    if n != 0 then .opaque
    else match readGraphAt d at_ with
      | some (g, _, _) => .graph g
      | none => .fault
  | none => .fault

/-! ### The structural facts -/

/-- Identifiers are the indices, counted from `n`. -/
def denseLocs : Nat → List Loc → Bool
  | _, [] => true
  | n, l :: ls => l.id == n && denseLocs (n + 1) ls

def denseEdges : Nat → List Edge → Bool
  | _, [] => true
  | n, e :: es => e.id == n && denseEdges (n + 1) es

def edgesInRange (n : Nat) (es : List Edge) : Bool := es.all fun e => decide (e.src < n ∧ e.dst < n)

def levelsOrdered (ls : List Loc) : Bool := ls.all fun l => decide (l.levelMin ≤ l.levelMax)

/-- The first fact a graph violates, by name. -/
def graphFault (g : Graph) : Option String :=
  if !denseLocs 0 g.locations then some "location-ids-not-dense"
  else if !denseEdges 0 g.edges then some "edge-ids-not-dense"
  else if !edgesInRange g.locations.length g.edges then some "edge-endpoint-out-of-range"
  else if !levelsOrdered g.locations then some "level-range-inverted"
  else none

theorem denseLocs_iff (ls : List Loc) : ∀ n, denseLocs n ls = true ↔
    ∀ i (h : i < ls.length), (ls[i]).id = n + i := by
  induction ls with
  | nil => intro n; simp [denseLocs]
  | cons l ls ih =>
    intro n
    simp only [denseLocs, Bool.and_eq_true, beq_iff_eq, ih]
    constructor
    · rintro ⟨h0, h⟩ i hi
      cases i with
      | zero => simpa using h0
      | succ j => have := h j (by simpa using hi); simp; omega
    · intro h
      refine ⟨by have := h 0 (by simp); simpa using this, fun j hj => ?_⟩
      have := h (j + 1) (by simpa using hj)
      simp at this; omega

theorem denseEdges_iff (es : List Edge) : ∀ n, denseEdges n es = true ↔
    ∀ i (h : i < es.length), (es[i]).id = n + i := by
  induction es with
  | nil => intro n; simp [denseEdges]
  | cons l ls ih =>
    intro n
    simp only [denseEdges, Bool.and_eq_true, beq_iff_eq, ih]
    constructor
    · rintro ⟨h0, h⟩ i hi
      cases i with
      | zero => simpa using h0
      | succ j => have := h j (by simpa using hi); simp; omega
    · intro h
      refine ⟨by have := h 0 (by simp); simpa using this, fun j hj => ?_⟩
      have := h (j + 1) (by simpa using hj)
      simp at this; omega

/-- Structural acceptance of the location graph: identifiers are dense (each is its
table index), every edge joins two locations of the table, and every level range is
ordered. -/
theorem graphFault_none (g : Graph) (h : graphFault g = none) :
    (∀ i (hi : i < g.locations.length), (g.locations[i]).id = i) ∧
    (∀ i (hi : i < g.edges.length), (g.edges[i]).id = i) ∧
    (∀ e ∈ g.edges, e.src < g.locations.length ∧ e.dst < g.locations.length) ∧
    (∀ l ∈ g.locations, l.levelMin ≤ l.levelMax) := by
  unfold graphFault at h
  split at h
  · simp at h
  rename_i h1
  split at h
  · simp at h
  rename_i h2
  split at h
  · simp at h
  rename_i h3
  split at h
  · simp at h
  rename_i h4
  have a := (denseLocs_iff g.locations 0).1 (by simpa using h1)
  have b := (denseEdges_iff g.edges 0).1 (by simpa using h2)
  refine ⟨fun i hi => by simpa using a i hi, fun i hi => by simpa using b i hi, ?_, ?_⟩
  · intro e he
    have h3' : edgesInRange g.locations.length g.edges = true := by simpa using h3
    unfold edgesInRange at h3'
    have := List.all_eq_true.1 h3' e he
    simpa using this
  · intro l hl
    have h4' : levelsOrdered g.locations = true := by simpa using h4
    unfold levelsOrdered at h4'
    have := List.all_eq_true.1 h4' l hl
    simpa using this

/-- Satisfiable: a two-location graph with one edge is accepted. -/
theorem graph_witness :
    graphFault { locations := [⟨0, 1, 5, none⟩, ⟨1, 1, 5, some 0⟩], edges := [⟨0, 0, 1⟩] } = none := by
  decide

end Aincrad.Content.Body
