import Aincrad.Content.Body

/-!
The battle pack body as far as the reader decodes it: body plans, species mirrors and
the calibration stamp.

Decoded: every body plan with its parts (parent, tissues, survival group, name tag, tags,
integrity, capacity contributions) and the plan's totals; the count of tags and capacities;
every species' name, body plan and `mirrors` link; the stamp among the pack's sources; and
all world-boss bridge records, including their phase, pattern and drop references.
Skipped by layout (framing checked, meaning not stated): everything else of the pack and
the bridge's non-boss fields, by the generated layouts of `Aincrad.Content.Layout`.
-/

namespace Aincrad.Content.Battle

open Layout

structure Part where
  parent : Option Nat
  tissues : List Nat
  survival : Option Nat
  nameTag : Nat
  integrity : Int
  tags : List Nat
  capacities : List (Nat × Int)
  deriving Repr, DecidableEq

structure Plan where
  parts : List Part
  capacityFull : List Int
  stumpBleed : Int
  stumpTreat : Option Nat
  deriving Repr, DecidableEq

structure Species where
  name : String
  body : Nat
  mirrors : Option String
  deriving Repr, DecidableEq

structure BossPhase where
  draw : Option Nat
  below : Int
  doctrine : Nat
  adds : Nat
  addsPer : Nat
  status : Option Nat
  deriving Repr, DecidableEq

structure BossBridge where
  mirrors : String
  species : Nat
  sentinel : Option Nat
  phases : List BossPhase
  patterns : List (String × Nat)
  drops : List (Nat × String)
  deriving Repr, DecidableEq

structure View where
  tagCount : Nat
  capacityCount : Nat
  equipmentCount : Nat
  statusCount : Nat
  doctrineCount : Nat
  bodies : List Plan
  species : List Species
  bridgeBosses : Option (List BossBridge)
  /-- The calibration stamp (digest in hex) among the pack's sources, if any. -/
  stamp : Option String
  deriving Repr

def zigzag (n : Nat) : Int := if n % 2 == 0 then ((n / 2 : Nat) : Int) else -(((n + 1) / 2 : Nat) : Int)

private def vi (d : ByteArray) (p : Nat) (bits : Nat) : Option (Nat × Nat) := Pack.varint d p bits

private def optV (d : ByteArray) (p : Nat) (bits : Nat) : Option (Option Nat × Nat) := do
  if p ≥ d.size then none
  match d.get! p with
  | 0 => some (none, p + 1)
  | 1 => (vi d (p + 1) bits).map fun (v, q) => (some v, q)
  | _ => none

private def optU8 (d : ByteArray) (p : Nat) : Option (Option Nat × Nat) := do
  if p ≥ d.size then none
  match d.get! p with
  | 0 => some (none, p + 1)
  | 1 => if p + 1 < d.size then some (some (d.get! (p + 1)).toNat, p + 2) else none
  | _ => none

private def vecV (d : ByteArray) (p : Nat) (bits : Nat) : Option (List Nat × Nat) := do
  let (n, p) ← vi d p 64
  if n > d.size then none
  Body.readMany (fun d p => vi d p bits) d n p []

private def readPart (d : ByteArray) (p : Nat) : Option (Part × Nat) := do
  let p ← Ty.skip env d .bool p
  let (tissues, p) ← vecV d p 16
  let (survival, p) ← optV d p 16
  let p ← Ty.skip env d .u8 p
  let p ← Ty.skip env d .str p
  let (nameTag, p) ← vi d p 16
  let (parent, p) ← optU8 d p
  let (_, p) ← vi d p 16
  let (zi, p) ← vi d p 32
  let (tags, p) ← vecV d p 16
  let p ← Ty.skip env d .bool p
  let (_, p) ← vi d p 32
  let (nc, p) ← vi d p 64
  if nc > d.size then none
  let (caps, p) ← Body.readMany (fun d p => do
      if p ≥ d.size then none
      let c := (d.get! p).toNat
      let (a, q) ← vi d (p + 1) 32
      pure ((c, zigzag a), q)) d nc p []
  let p ← Ty.skip env d (.vec .u8) p
  let p ← Ty.skip env d (.enum [[], [], []]) p
  let (_, p) ← optU8 d p
  pure ({ parent := parent, tissues, survival, nameTag, integrity := zigzag zi, tags, capacities := caps }, p)

private def readPlan (d : ByteArray) (p : Nat) : Option (Plan × Nat) := do
  let p ← Ty.skip env d .str p
  let (np, p) ← vi d p 64
  if np > d.size then none
  let (parts, p) ← Body.readMany readPart d np p []
  let (_, p) ← vi d p 32
  let (_, p) ← vi d p 32
  let (nf, p) ← vi d p 64
  if nf > d.size then none
  let (full, p) ← Body.readMany (fun d p => (vi d p 32).map fun (v, q) => (zigzag v, q)) d nf p []
  if p ≥ d.size then none
  let p := p + 1
  let (bleed, p) ← vi d p 32
  let (treat, p) ← optV d p 16
  pure ({ parts, capacityFull := full, stumpBleed := zigzag bleed, stumpTreat := treat }, p)

private def readSpecies (d : ByteArray) (p : Nat) : Option (Species × Nat) := do
  let layout ← env "SpeciesDef"
  let .record ts := layout | none
  -- name is field 7, body field 8, mirrors field 19
  let rec go (i : Nat) (ts : List Ty) (p : Nat) (name : String) (body : Nat) (mirrors : Option String) :
      Option (Species × Nat) :=
    match ts with
    | [] => some ({ name, body, mirrors }, p)
    | t :: rest =>
      if i == 7 then
        match Pack.string d p with
        | some (_, a, b) => go (i + 1) rest b ((String.fromUTF8? (d.extract a b)).getD "") body mirrors
        | none => none
      else if i == 8 then
        match vi d p 16 with
        | some (v, q) => go (i + 1) rest q name v mirrors
        | none => none
      else if i == 19 then
        match (if p < d.size then some (d.get! p) else none) with
        | some 0 => go (i + 1) rest (p + 1) name body none
        | some 1 =>
          match Pack.string d (p + 1) with
          | some (_, a, b) => go (i + 1) rest b name body (some ((String.fromUTF8? (d.extract a b)).getD ""))
          | none => none
        | _ => none
      else
        match Ty.skip env d t p with
        | some q => go (i + 1) rest q name body mirrors
        | none => none
  go 0 ts p "" 0 none
where
  _unused : Unit := ()

private def readText (d : ByteArray) (p : Nat) : Option (String × Nat) := do
  let (_, a, b) ← Pack.string d p
  let value ← String.fromUTF8? (d.extract a b)
  pure (value, b)

private def readBossPhase (d : ByteArray) (p : Nat) : Option (BossPhase × Nat) := do
  let (draw, p) ← optV d p 16
  let (below, p) ← vi d p 32
  let (doctrine, p) ← vi d p 16
  let (adds, p) ← vi d p 16
  let (addsPer, p) ← vi d p 16
  let (status, p) ← optV d p 16
  pure ({ draw, below := zigzag below, doctrine, adds, addsPer, status }, p)

private def readBossBridge (d : ByteArray) (p : Nat) : Option (BossBridge × Nat) := do
  let (mirrors, p) ← readText d p
  let (species, p) ← vi d p 16
  let (sentinel, p) ← optV d p 16
  let (phaseCount, p) ← vi d p 64
  if phaseCount > d.size then none
  let (phases, p) ← Body.readMany readBossPhase d phaseCount p []
  let (patternCount, p) ← vi d p 64
  if patternCount > d.size then none
  let (patterns, p) ← Body.readMany (fun d p => do
    let (name, p) ← readText d p
    let (tag, p) ← vi d p 16
    pure ((name, tag), p)) d patternCount p []
  let (dropCount, p) ← vi d p 64
  if dropCount > d.size then none
  let (drops, p) ← Body.readMany (fun d p => do
    let (tag, p) ← vi d p 16
    let (item, p) ← readText d p
    pure ((tag, item), p)) d dropCount p []
  pure ({ mirrors, species, sentinel, phases, patterns, drops }, p)

/-- The boss records at the tail of the optional bridge. Other bridge fields are framed
and skipped according to `BridgeDef`; each Illfang field used here is decoded explicitly. -/
private def readBridgeBosses (d : ByteArray) (p : Nat) : Option (Option (List BossBridge) × Nat) := do
  if p ≥ d.size then none
  match d.get! p with
  | 0 => some (none, p + 1)
  | 1 => do
    let bridge ← env "BridgeDef"
    let .record fields := bridge | none
    let bossesAt ← Ty.skip env d (.record (fields.take 21)) (p + 1)
    let (n, p) ← vi d bossesAt 64
    if n > d.size then none
    let (bosses, p) ← Body.readMany readBossBridge d n p []
    pure (some bosses, p)
  | _ => none

/-- Read the pack from the byte after its header. `none` is a framing fault of the part
read. -/
def read (d : ByteArray) (at_ : Nat) : Option View := do
  let layout ← env "BattlePack"
  let .record fields := layout | none
  -- field starts, in order
  let rec starts (ts : List Ty) (p : Nat) (acc : Array Nat) : Option (Array Nat × Nat) :=
    match ts with
    | [] => some (acc, p)
    | t :: rest => do
      let q ← Ty.skip env d t p
      starts rest q (acc.push p)
  let (_, bodyEnd) ← starts fields at_ #[]
  if bodyEnd != d.size then none
  let bodiesAt := 14
  let speciesAt := 27
  let (pre, _) ← starts (fields.take bodiesAt) at_ #[]
  let beforeBodies ← Ty.skip env d (.record (fields.take bodiesAt)) at_
  let (pre2, speciesStart) ← starts ((fields.drop bodiesAt).take (speciesAt - bodiesAt)) beforeBodies #[]
  let (tagCount, _) ← vi d pre[7]! 64
  let (capCount, _) ← vi d pre[9]! 64
  let (equipmentCount, _) ← vi d pre2[5]! 64
  let (statusCount, _) ← vi d pre2[8]! 64
  let (doctrineCount, _) ← vi d pre2[12]! 64
  let (srcN, sp) ← vi d pre[4]! 64
  if srcN > d.size then none
  let (srcs, _) ← Body.readMany Body.readSource d srcN sp []
  let stamp := (srcs.find? fun (path, _) => path == "@calibration/v1").map (·.2)
  let (nb, bp) ← vi d beforeBodies 64
  if nb > d.size then none
  let (bodies, _) ← Body.readMany readPlan d nb bp []
  let _ := pre2
  let (ns, sp) ← vi d speciesStart 64
  if ns > d.size then none
  let (species, _) ← Body.readMany readSpecies d ns sp []
  let bridgeAt ← Ty.skip env d (.record (fields.take (fields.length - 1))) at_
  let (bridgeBosses, _) ← readBridgeBosses d bridgeAt
  pure (View.mk tagCount capCount equipmentCount statusCount doctrineCount bodies species bridgeBosses stamp)

/-- The names of the world pack's monsters, which follow the edge list directly. -/
def worldMonsters (d : ByteArray) (at_ : Nat) : Option (List String) := do
  let (_, _, p) ← Body.readGraphAt d at_
  let (n, p) ← vi d p 64
  if n > d.size then none
  let layout ← env "MonsterDef"
  let .record fields := layout | none
  let (names, _) ← Body.readMany (fun d p => do
      let (_, p) ← vi d p 16
      let (_, a, b) ← Pack.string d p
      let q ← Ty.skip env d (.record (fields.drop 2)) b
      pure ((String.fromUTF8? (d.extract a b)).getD "", q)) d n p []
  pure names

/-! ### Declared ranges, references and graph invariants of a body plan -/

/-- Following parents from `i` reaches a root within `fuel` steps. -/
def climbs (parents : List (Option Nat)) : Nat → Nat → Bool
  | 0, _ => false
  | f + 1, i =>
    match parents[i]? with
    | some none => true
    | some (some j) => climbs parents f j
    | none => false

def partOk (tagCount capCount n : Nat) (p : Part) : Bool :=
  decide (p.nameTag < tagCount) && p.tags.contains p.nameTag &&
  p.tags.all (fun t => decide (t < tagCount)) && p.tissues.all (fun t => decide (t < tagCount)) &&
  p.survival.all (fun t => decide (t < tagCount)) && p.parent.all (fun j => decide (j < n)) &&
  decide (0 < p.integrity) &&
  p.capacities.all (fun (c, a) => decide (c < capCount) && decide (0 ≤ a))

def capTotals (capCount : Nat) (parts : List Part) : List Int :=
  (List.range capCount).map fun c =>
    parts.foldl (fun acc p => acc + (p.capacities.filter (·.1 == c)).foldl (fun a x => a + x.2) 0) 0

def planOk (tagCount capCount : Nat) (b : Plan) : Bool :=
  decide (1 ≤ b.parts.length ∧ b.parts.length ≤ 64) &&
  decide (b.capacityFull.length = capCount) &&
  b.parts.all (partOk tagCount capCount b.parts.length) &&
  decide (capTotals capCount b.parts = b.capacityFull) &&
  decide (0 ≤ b.stumpBleed) && decide ((0 < b.stumpBleed) = b.stumpTreat.isSome) &&
  b.stumpTreat.all (fun t => decide (t < tagCount)) &&
  (List.range b.parts.length).all (climbs (b.parts.map (·.parent)) b.parts.length)

/-- The first fact a battle view violates, by name. -/
def planFault (v : View) : Option String :=
  if !v.bodies.all (planOk v.tagCount v.capacityCount) then some "body-plan"
  else if !v.species.all (fun s => decide (s.body < v.bodies.length)) then some "species-body"
  else none

theorem planFault_none (v : View) (h : planFault v = none) :
    (∀ b ∈ v.bodies, 1 ≤ b.parts.length ∧ b.parts.length ≤ 64) ∧
    (∀ b ∈ v.bodies, b.capacityFull.length = v.capacityCount ∧
      capTotals v.capacityCount b.parts = b.capacityFull) ∧
    (∀ b ∈ v.bodies, ∀ p ∈ b.parts, p.nameTag < v.tagCount ∧ p.nameTag ∈ p.tags ∧
      (∀ t ∈ p.tags, t < v.tagCount) ∧ (∀ t ∈ p.tissues, t < v.tagCount) ∧ 0 < p.integrity) ∧
    (∀ b ∈ v.bodies, ∀ p ∈ b.parts, ∀ j, p.parent = some j → j < b.parts.length) ∧
    (∀ b ∈ v.bodies, ∀ i, i < b.parts.length → climbs (b.parts.map (·.parent)) b.parts.length i = true) ∧
    (∀ s ∈ v.species, s.body < v.bodies.length) := by
  unfold planFault at h
  split at h
  · simp at h
  rename_i h1
  split at h
  · simp at h
  rename_i h2
  have hb : ∀ b ∈ v.bodies, planOk v.tagCount v.capacityCount b = true := by
    intro b hb
    have : v.bodies.all (planOk v.tagCount v.capacityCount) = true := by simpa using h1
    exact List.all_eq_true.1 this b hb
  have hs : v.species.all (fun s => decide (s.body < v.bodies.length)) = true := by simpa using h2
  refine ⟨?_, ?_, ?_, ?_, ?_, ?_⟩
  · intro b hbm
    have := hb b hbm
    simp only [planOk, Bool.and_eq_true, decide_eq_true_eq, and_assoc] at this
    exact ⟨this.1, this.2.1⟩
  · intro b hbm
    have := hb b hbm
    simp only [planOk, Bool.and_eq_true, decide_eq_true_eq, and_assoc] at this
    exact ⟨this.2.2.1, this.2.2.2.2.1⟩
  · intro b hbm p hp
    have := hb b hbm
    simp only [planOk, Bool.and_eq_true, decide_eq_true_eq, and_assoc] at this
    have hpo := List.all_eq_true.1 this.2.2.2.1 p hp
    simp only [partOk, Bool.and_eq_true, decide_eq_true_eq, List.all_eq_true,
      List.contains_iff_mem, and_assoc] at hpo
    obtain ⟨a, b', c, d, _, _, g, _⟩ := hpo
    exact ⟨a, b', c, d, g⟩
  · intro b hbm p hp j hj
    have := hb b hbm
    simp only [planOk, Bool.and_eq_true, decide_eq_true_eq, and_assoc] at this
    have hpo := List.all_eq_true.1 this.2.2.2.1 p hp
    simp only [partOk, Bool.and_eq_true, decide_eq_true_eq, List.all_eq_true,
      List.contains_iff_mem, and_assoc] at hpo
    obtain ⟨_, _, _, _, _, hp', _, _⟩ := hpo
    rw [hj] at hp'
    simpa using hp'
  · intro b hbm i hi
    have := hb b hbm
    simp only [planOk, Bool.and_eq_true, decide_eq_true_eq, and_assoc] at this
    have hr : (List.range b.parts.length).all (climbs (b.parts.map (·.parent)) b.parts.length) = true :=
      this.2.2.2.2.2.2.2.2
    exact List.all_eq_true.1 hr i (by simpa using hi)
  · intro s hsm
    simpa using List.all_eq_true.1 hs s hsm

/-- The seven-part showcase body has two independent head branches with one eye each and
matching capacity totals. This closed instance makes `planOk` check that shape, not only a
minimal witness. -/
def showcasePlanInstance : Plan :=
  { parts := [
      ⟨none, [2, 3, 5], none, 26, 150, [0, 1, 26], [(7, 1000), (1, 1000), (6, 1000)]⟩,
      ⟨some 0, [2, 3, 5, 6], none, 68, 40, [10, 24, 68], []⟩,
      ⟨some 1, [2, 3, 5, 9], some 70, 69, 60, [7, 69], []⟩,
      ⟨some 0, [2, 3, 5, 6], none, 71, 40, [10, 24, 71], []⟩,
      ⟨some 3, [2, 3, 5, 9], some 70, 72, 60, [7, 72], []⟩,
      ⟨some 2, [2, 3, 21], none, 22, 15, [8, 21, 22], [(5, 500)]⟩,
      ⟨some 4, [2, 3, 21], none, 23, 15, [8, 21, 23], [(5, 500)]⟩],
    capacityFull := [0, 1000, 0, 0, 0, 1000, 1000, 1000, 0],
    stumpBleed := 4,
    stumpTreat := some 25 }

theorem showcase_plan_instance_valid : planOk 302 9 showcasePlanInstance = true := by
  decide

def bossBridgeOk (tagCount speciesCount doctrineCount statusCount equipmentCount : Nat)
    (boss : BossBridge) : Bool :=
  decide (boss.species < speciesCount) &&
  boss.sentinel.all (fun id => decide (id < speciesCount)) &&
  (match boss.phases with
   | [] => false
   | first :: rest => decide (first.below = 1000) &&
       rest.all (fun phase => decide (1 ≤ phase.below ∧ phase.below < 1000)) &&
       (boss.phases.zip (boss.phases.drop 1)).all (fun (a, b) => decide (a.below > b.below))) &&
  boss.phases.all (fun phase =>
    decide (phase.doctrine < doctrineCount) && phase.status.all (fun id => decide (id < statusCount)) &&
      phase.draw.all (fun id => decide (id < equipmentCount)) &&
      decide (phase.adds > 0 ∨ phase.addsPer = 0) &&
      decide (phase.adds = 0 ∨ boss.sentinel.isSome)) &&
  boss.patterns.all (fun (_, tag) => decide (tag < tagCount)) &&
  boss.drops.all (fun (tag, _) => decide (tag < tagCount))

/-- This predicate checks the boss bridge's decoded ID bounds and phase ordering. It does
not claim the world-side mirror, pattern, drop or carried-weapon relations. -/
def illfangBridgeInstance : BossBridge :=
  { mirrors := "Illfang the Kobold Lord",
    species := 12,
    sentinel := some 7,
    phases := [
      ⟨none, 1000, 6, 0, 0, none⟩,
      ⟨none, 500, 7, 1, 3, some 1⟩,
      ⟨some 33, 250, 8, 0, 0, some 2⟩],
    patterns := [("Axe and Buckler", 101), ("Sentinels", 102), ("Nodachi", 103), ("Talwar", 104)],
    drops := [(20, "Lord's Tail Spine")] }

theorem illfang_bridge_instance_valid :
    bossBridgeOk 302 184 71 166 675 illfangBridgeInstance = true := by
  decide

def bridgeBossFault (v : View) : Option String :=
  match v.bridgeBosses with
  | none => some "bridge-absent"
  | some bosses =>
    if bosses.all (bossBridgeOk v.tagCount v.species.length v.doctrineCount v.statusCount v.equipmentCount)
    then none else some "boss-bridge"

theorem bridgeBossFault_none (v : View) (h : bridgeBossFault v = none) :
    ∀ boss ∈ v.bridgeBosses.getD [],
      bossBridgeOk v.tagCount v.species.length v.doctrineCount v.statusCount v.equipmentCount boss = true := by
  cases hb : v.bridgeBosses with
  | none => simp [bridgeBossFault, hb] at h
  | some bosses =>
    simp [bridgeBossFault, hb] at h
    intro boss hmem
    exact h boss hmem

/-- Satisfiable: a single-part body with one capacity and one tag. -/
theorem plan_witness :
    let part : Part := ⟨none, [], none, 0, 5, [0], [(0, 3)]⟩
    let plan : Plan := ⟨[part], [3], 0, none⟩
    planFault (View.mk 1 1 0 0 0 [plan] [⟨"x", 0, none⟩] none none) = none := by
  decide

/-! ### Cross-pack links: mirrors and the calibration stamp -/

/-- Every species that names a world monster names one that exists, and every world
monster is named by exactly one species. -/
def mirrorFault (names : List String) (species : List Species) : Option String :=
  if !species.all (fun s => match s.mirrors with | some n => names.contains n | none => true)
  then some "mirror-of-nothing"
  else if !names.all (fun n => decide ((species.filter (·.mirrors == some n)).length = 1))
  then some "monster-without-single-counterpart"
  else none

theorem mirrorFault_none (names : List String) (species : List Species)
    (h : mirrorFault names species = none) :
    (∀ s ∈ species, ∀ n, s.mirrors = some n → n ∈ names) ∧
    (∀ n ∈ names, (species.filter (·.mirrors == some n)).length = 1) := by
  unfold mirrorFault at h
  split at h
  · simp at h
  rename_i h1
  split at h
  · simp at h
  rename_i h2
  refine ⟨?_, ?_⟩
  · intro s hs n hn
    have := List.all_eq_true.1 (by simpa using h1) s hs
    rw [hn] at this
    simpa using this
  · intro n hn
    have h2' : ∀ n ∈ names, (species.filter (·.mirrors == some n)).length = 1 := by
      simpa [List.all_eq_true] using h2
    exact h2' n hn

/-- The calibration stamps of the two packs are equal; both absent compares equal
(observed, debt R-F2). -/
def stampFault (world battle : Option String) : Option String :=
  if world == battle then none else some "stamp-differs"

theorem stampFault_none (w b : Option String) (h : stampFault w b = none) : w = b := by
  unfold stampFault at h
  split at h
  · simpa using ‹(w == b) = true›
  · simp at h

theorem mirror_witness :
    mirrorFault ["a", "b"] [⟨"A", 0, some "a"⟩, ⟨"B", 0, some "b"⟩, ⟨"player", 0, none⟩] = none := by
  decide

end Aincrad.Content.Battle
