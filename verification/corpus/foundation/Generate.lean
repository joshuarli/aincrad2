import Aincrad.Foundation

/-!
Generator of the foundation boundary vectors. Every expected value is computed here, by
the Lean model of `Aincrad.Foundation`, never read from Rust.

    cd verification/lean
    lake env lean --run ../corpus/foundation/Generate.lean boundary   > ../corpus/foundation/boundary.jsonl
    lake env lean --run ../corpus/foundation/Generate.lean rng        > ../corpus/foundation/rng-seeds.jsonl
    lake env lean --run ../corpus/foundation/Generate.lean matrix                # larger cross product, stdout only

One record per line: the request of the verification wire (`v`, `id`, `profile`, `op`)
followed by `expect`, the class and values the model returns.
-/

open Aincrad.Semantics Aincrad.Foundation

def q (s : String) : String := "\"" ++ s ++ "\""
def num (n : Int) : String := q (toString n)

/-- `camelCase` to `kebab-case`. -/
def kebabRaw (s : String) : String :=
  s.foldl (fun acc c => if c.isUpper then acc ++ "-" ++ (String.singleton c.toLower) else acc.push c) ""

/-- The constructor name of a derived `Repr`: the component after the last dot. -/
def kebab (s : String) : String := kebabRaw ((s.splitOn ".").getLast!)

def obj (fields : List (String × String)) : String :=
  "{" ++ ",".intercalate (fields.map fun (k, v) => q k ++ ":" ++ v) ++ "}"

def arr (xs : List String) : String := "[" ++ ",".intercalate xs ++ "]"

def applied (value : Int) : String := obj [("applied", obj [("value", num value)])]
def refusedC (c : String) : String := obj [("refused", obj [("class", q c)])]
def failureC (c : String) : String := obj [("integrity-failure", obj [("class", q c)])]

def record (id : String) (op : String) (args : List (String × String)) (expect : String) : String :=
  "{\"v\":1,\"id\":" ++ q id ++ ",\"profile\":\"reference-v1\",\"op\":" ++ obj [(op, obj args)] ++
    ",\"expect\":" ++ expect ++ "}"

def arithExpect : ArithOutcome → String
  | .applied v => applied v
  | .refused .quotientOverflow => refusedC "quotient-overflow"
  | .integrityFailure f => failureC (kebab (toString (repr f)))
  | .yielded => "{\"yielded\":{}}"
  | .ended => "{\"ended\":{}}"

def ceilExpect : CeilOutcome → String
  | .applied v => applied v
  | .integrityFailure f => failureC (kebab (toString (repr f)))
  | .refused e => nomatch e
  | .yielded => "{\"yielded\":{}}"
  | .ended => "{\"ended\":{}}"

def decodeExpect : DecodeOutcome → String
  | .applied v => applied v
  | .refused .outOfRange => refusedC "out-of-range"
  | .integrityFailure e => nomatch e
  | .yielded => "{\"yielded\":{}}"
  | .ended => "{\"ended\":{}}"

def optExpect (cls : String) : Option Int → String
  | some v => applied v
  | none => failureC cls

def i64Edges : List Int := [i64Min, -1, 0, 1, i64Max]
def i64Divisors : List Int := [-1, 0, 1, 1000, i64Max]

def boundaryLines : List String := Id.run do
  let mut out : Array String := #[]
  let add : Array String → String → List (String × String) → String → Array String :=
    fun acc op args e => acc.push (record "" op args e)
  -- mul-div family
  for a in i64Edges do
    for b in i64Edges do
      for c in i64Divisors do
        out := add out "mul-div" [("a", num a), ("b", num b), ("c", num c)] (arithExpect (mulDiv a b c))
        out := add out "mul-div-wide" [("a", num a), ("b", num b), ("c", num c)] (arithExpect (mulDivWide a b c))
        out := add out "try-mul-div-wide" [("a", num a), ("b", num b), ("c", num c)] (arithExpect (tryMulDivWide a b c))
  -- named notable cases
  for (a, b, c) in [((-1 : Int), (1 : Int), (1000 : Int)), (-1001, 1, 1000), (-1, -1, 1000), (i64Min, -1, 1),
      (i64Max, 2, 2), (i64Min, i64Max, i64Max), (i64Max, i64Max, i64Max), (i64Min, i64Min, i64Max)] do
    out := add out "mul-div" [("a", num a), ("b", num b), ("c", num c)] (arithExpect (mulDiv a b c))
    out := add out "mul-div-wide" [("a", num a), ("b", num b), ("c", num c)] (arithExpect (mulDivWide a b c))
    out := add out "try-mul-div-wide" [("a", num a), ("b", num b), ("c", num c)] (arithExpect (tryMulDivWide a b c))
  -- unsigned-divisor helper
  for a in [i64Min, -1, 1, i64Max] do
    for b in [i64Min, -1, 1, i64Max] do
      for c in [0, 1, i64Max + 1, u64Max] do
        out := add out "mul-div-wide-u64" [("a", num a), ("b", num b), ("c", num c)] (arithExpect (mulDivWideU64 a b c))
  -- ceiling division
  for a in [(-1 : Int), 0, 1, 6, 7, 8, i64Max - 1, i64Max] do
    for b in [(-1 : Int), 0, 1, 2, 7, i64Max] do
      out := add out "ceil-div" [("a", num a), ("b", num b)] (ceilExpect (ceilDiv a b))
  for a in [(0 : Int), 1, 7, u32Max, u32Max * u32Max, u64Max - 1, u64Max] do
    for b in [(0 : Int), 1, 2, 7, u32Max, u64Max] do
      out := add out "ceil-div-u64" [("a", num a), ("b", num b)] (ceilExpect (ceilDivU64 a b))
  for t in [(0 : Int), 1, 7, 12, u32Max / 1000, u32Max / 1000 + 1, u32Max] do
    for r in [(0 : Int), 1, 500, 1000, 1300, 2000, u32Max] do
      let e : String := match scaled t r with
        | .applied v => applied v
        | .integrityFailure f => failureC (kebab (toString (repr f)))
        | .refused e => nomatch e
        | .yielded => "{\"yielded\":{}}"
        | .ended => "{\"ended\":{}}"
      out := add out "scaled" [("ticks", num t), ("rate_permille", num r)] e
  -- permille, signed, score
  for v in [i32Min, -1001, -1000, -1, 0, 1, 999, 1000, 1001, i32Max] do
    out := add out "permille-new" [("v", num v)] (applied (permilleNew v))
    out := add out "signed-new" [("v", num v)] (applied (signedNew v))
  for v in [(0 : Int), 1, 999, 1000, 1001, 65535] do
    out := add out "permille-decode" [("v", num v)] (decodeExpect (permilleDecode v))
  for v in [i16Min, -1001, -1000, -1, 0, 1000, 1001, i16Max] do
    out := add out "signed-decode" [("v", num v)] (decodeExpect (signedDecode v))
  for a in [i32Min, -1, 0, 1, i32Max] do
    for b in [i32Min, -1, 0, 1, i32Max] do
      out := add out "score-add" [("a", num a), ("b", num b)] (applied (scoreAdd a b))
  -- curve
  let curves : List (List (Int × Int)) :=
    [[(0, 0), (1, 1)], [(-300, 1000), (0, 800), (200, 100), (400, 0)], [(0, 0), (0, 1)], [(5, 0), (4, 1)],
     [(0, 0)], [(i32Min, i32Min), (i32Max, i32Max)], [(i32Min, -2), (i32Max, i32Max)],
     [(i32Min, 2), (i32Max, i32Min)], [(0, i32Min), (1, i32Max)], [(i32Min, 17), (i32Max, 17)],
     [(0, 0), (1, 1), (2, 2), (3, 3), (4, 4), (5, 5), (6, 6), (7, 7)],
     [(0, 0), (1, 1), (2, 2), (3, 3), (4, 4), (5, 5), (6, 6), (7, 7), (8, 8)]]
  for pts in curves do
    let encoded := arr (pts.map fun (x, y) => arr [num x, num y])
    for x in [i32Min, -1, 0, 1, 100, i32Max - 1, i32Max] do
      let e : String :=
        if curveValid pts then
          match curveEval pts x with
          | some v => applied v
          | none => failureC "mul-div-or-narrowing"
        else refusedC "curve-invalid"
      out := add out "curve-eval" [("points", encoded), ("x", num x)] e
  -- time
  for t in [(0 : Int), 1, u32Max - 1, u32Max] do
    for m in [(0 : Int), 1, u32Max - 1, u32Max] do
      let e := match plusMinutes t m with
        | .applied v => applied v
        | .integrityFailure f => failureC (kebab (toString (repr f)))
        | .refused e => nomatch e
        | .yielded => "{\"yielded\":{}}"
        | .ended => "{\"ended\":{}}"
      out := add out "plus-minutes" [("t", num t), ("m", num m)] e
  for t in [(0 : Int), 359, 360, u32Max - 1, u32Max] do
    out := add out "sim-day" [("t", num t)] (applied (simDay t))
    out := add out "sim-minute-of-day" [("t", num t)] (applied (simMinuteOfDay t))
  let instantExpect : InstantOutcome → String := fun
    | .applied i => obj [("applied", obj [("minute", num i.minute), ("subminute_millis", num i.sub)])]
    | .refused r => refusedC (kebab (toString (repr r)))
    | .integrityFailure e => nomatch e
    | .yielded => "{\"yielded\":{}}"
    | .ended => "{\"ended\":{}}"
  for m in [(0 : Int), 5, u32Max] do
    for s in [(0 : Int), 1, 59999, 60000, 65535] do
      out := add out "instant-new" [("minute", num m), ("subminute_millis", num s)] (instantExpect (instantNew m s))
  -- `literal` is a struct literal bypass: the pair is stored as given, whatever its fraction.
  for m in [(0 : Int), 5, u32Max - 1, u32Max] do
    for s in [(0 : Int), 59999, 60000, 65535] do
      for ms in [(0 : Int), 1, 59999, 60000, u32Max] do
        out := add out "instant-add-millis"
          [("minute", num m), ("subminute_millis", num s), ("stored", q "literal"), ("millis", num ms)]
          (instantExpect (checkedAddMillis ⟨m, s⟩ ms))
  for tick in [(0 : Int), 1, 60000, u32Max] do
    for millis in [(0 : Int), 1, 1000, 65535] do
      for m in [(0 : Int), u32Max] do
        out := add out "tick-instant"
          [("minute", num m), ("subminute_millis", num 59999), ("tick", num tick), ("millis", num millis)]
          (instantExpect (tickInstant ⟨m, 59999⟩ tick millis))
  -- battle numeric policy
  let narrowed : ArithOutcome → String := fun
    | .applied q => if FitsI32 q then applied q else failureC "narrowing-overflow"
    | _ => failureC "product-overflow"
  for v in [i32Min, -1, 0, 1, i32Max] do
    for p in [i32Min, -1, 0, 1, 1000, i32Max] do
      out := add out "pm" [("value", num v), ("permille", num p)] (narrowed (mulDiv v p 1000))
      let e := if p ≤ 0 then applied 0 else narrowed (mulDiv v 1000 p)
      out := add out "share" [("value", num v), ("whole", num p)] e
  for m in [(0 : Int), 5, u32Max] do
    for s in [(0 : Int), 59999, 60000, 65535] do
      out := add out "instant-decode" [("minute", num m), ("subminute_millis", num s)] (instantExpect (instantNew m s))
  for s in [(0 : Int), 59999, 60000] do
    for ms in [(0 : Int), 1, 59999, u32Max] do
      let e := match instantNew 5 s with
        | .applied i => instantExpect (checkedAddMillis i ms)
        | other => instantExpect other
      out := add out "instant-add-millis"
        [("minute", num 5), ("subminute_millis", num s), ("stored", q "constructed"), ("millis", num ms)] e
  -- identity
  let allocExpect : Allocation → String := fun
    | .applied (id, next) => obj [("applied", obj [("id", num id), ("next", num next)])]
    | .integrityFailure f => failureC (kebab (toString (repr f)))
    | .refused e => nomatch e
    | .yielded => "{\"yielded\":{}}"
    | .ended => "{\"ended\":{}}"
  for (w, mx) in [("u32", u32Max), ("u64", u64Max)] do
    for n in [(0 : Int), 1, mx - 2, mx - 1, mx] do
      out := add out "alloc-counter" [("kind", q "checked"), ("width", q w), ("next", num n)]
        (allocExpect (allocCounter .checkedNamed mx n))
      out := add out "alloc-counter" [("kind", q "plus-one"), ("width", q w), ("next", num n)]
        (allocExpect (allocCounter .uncheckedPlusOne mx n))
  for len in [(0 : Int), u32Max - 1, u32Max, u32Max + 1] do
    out := add out "alloc-by-length" [("len", num len)] (allocExpect (allocByLength u32Max len))
  -- bounded sequences
  let vecExpect : VecOutcome Nat → String := fun
    | .applied l => obj [("applied", obj [("length", num l.length)])]
    | .refused (.pushRejected _) => refusedC "push-rejected"
    | .refused (.tooLong items) => obj [("refused", obj [("class", q "too-long"), ("length", num items.length)])]
    | .integrityFailure f => failureC (kebab (toString (repr f)))
    | .yielded => "{\"yielded\":{}}"
    | .ended => "{\"ended\":{}}"
  for cap in ([0, 1, 3, 48, 64] : List Nat) do
    for len in ([0, 1, cap - 1, cap, cap + 1] : List Nat) do
      out := add out "fixed-vec-try-from" [("capacity", num (cap : Int)), ("length", num (len : Int))]
        (vecExpect (tryFromVec cap (List.range len)))
      out := add out "fixed-vec-push-all" [("capacity", num (cap : Int)), ("length", num (len : Int))]
        (vecExpect (fromItems cap (List.range len)))
      if len ≤ cap then
        out := add out "fixed-vec-try-push" [("capacity", num (cap : Int)), ("length", num (len : Int))]
          (vecExpect (tryPush cap (List.range len) 0))
  -- assign identities in order
  let mut result : Array String := #[]
  let mut i := 0
  for line in out do
    i := i + 1
    let id := "fnd-" ++ (String.ofList (Nat.toDigits 10 (100000 + i))).drop 1
    result := result.push ((line.replace "\"id\":\"\"" ("\"id\":\"" ++ id ++ "\"")))
  return result.toList

def rngTuples : List (UInt64 × UInt64 × UInt64 × UInt64) :=
  [(0, 0, 0, 0), (1, 1, 0, 0), (0, 1, 1, 0), (0, 1, 0, 1), (42, 5, 7, 11),
   (0xFFFFFFFFFFFFFFFF, 33, 0xFFFF, 0xFFFFFFFF), (0x8000000000000000, 12, 0xFFFFFFFF, 0xFFFFFFFFFFFFFFFF),
   (1, 0xBA771E01, 3, 0xFFFFFFFF), (1, 0xBA771E09, 0xFFFF, 7), (1, 0x686974, 5, 0), (2, 1, 0, 0),
   (0x9E3779B97F4A7C15, 0xFFFFFFFFFFFFFFFF, 0xFFFFFFFFFFFFFFFF, 0xFFFFFFFFFFFFFFFF)]

def dec (n : UInt64) : String := toString n.toNat

def rngLines : List String := Id.run do
  let mut out : Array String := #[]
  let mut i := 0
  let nextId : Nat → String := fun n => "rng-" ++ (String.ofList (Nat.toDigits 10 (10000 + n))).drop 1
  for x in [(0 : UInt64), 1, 0xFFFFFFFFFFFFFFFF, 0x9E3779B97F4A7C15, 0x8000000000000000] do
    i := i + 1
    out := out.push (record (nextId i) "splitmix64" [("x", q (dec x))] (applied (splitmix64 x).toNat))
  -- the reference seeding procedure with explicit state and sequence
  for (st, sq) in [((42 : UInt64), (54 : UInt64)), (0, 0), (1, 0), (0, 1), (0xFFFFFFFFFFFFFFFF, 0xFFFFFFFFFFFFFFFF),
      (0x8000000000000000, 0x8000000000000000)] do
    i := i + 1
    let g := Pcg32.new st sq
    out := out.push (record (nextId i) "pcg-seed-draws"
      [("init_state", q (dec st)), ("init_seq", q (dec sq)), ("count", q "6")]
      (obj [("applied", obj [("inc", q (dec g.inc)), ("values", arr ((g.take 6).map fun d => q (toString d.toNat)))])]))
  for (s, t, a, b) in rngTuples do
    let tup : List (String × String) := [("seed", q (dec s)), ("tag", q (dec t)), ("a", q (dec a)), ("b", q (dec b))]
    i := i + 1
    out := out.push (record (nextId i) "stream-key" tup (applied (streamKey s t a b).toNat))
    i := i + 1
    let draws := (stream s t a b).take 6
    out := out.push (record (nextId i) "stream-draws" (tup ++ [("count", q "6")])
      (obj [("applied", obj [("values", arr (draws.map fun d => q (toString d.toNat)))])]))
    for hi in [(1 : UInt32), 2, 3, 1000, 2147483648, 3000000000, 4294967295] do
      i := i + 1
      let r := stream s t a b
      let fuel := 64
      let e : String := match rangeFuel fuel r 0 hi with
        | .drawn v f r' =>
          let k := ((List.range (fuel + 1)).find? fun k => Pcg32.advance k r == r').getD 0
          obj [("applied", obj [("value", q (toString v.toNat)), ("fraction", q (toString f.toNat)),
            ("raw_draws", q (toString k))])]
        | .inconclusive => "{\"inconclusive\":{}}"
        | .emptyRange => failureC "empty-range"
      out := out.push (record (nextId i) "stream-range"
        (tup ++ [("lo", q "0"), ("hi", q (toString hi.toNat)), ("fuel", q "64")]) e)
    for p in [(0 : UInt64), 1, 500, 999, 1000] do
      i := i + 1
      let (hit, _) := (stream s t a b).roll p
      out := out.push (record (nextId i) "stream-roll" (tup ++ [("permille", q (dec p))])
        (obj [("applied", obj [("value", q (toString hit))])]))
  for tag in [(1 : Nat), 2, 9] do
    for (s, a, c) in [((0 : UInt64), (0 : UInt64), (0 : UInt64)), (7, 3, 0xFFFFFFFF), (0xFFFFFFFFFFFFFFFF, 0xFFFF, 5)] do
      i := i + 1
      let g := stream s (UInt64.ofNat (battleSpace ||| tag)) a c
      out := out.push (record (nextId i) "battle-stream-draws"
        [("seed", q (dec s)), ("tag", q (toString tag)), ("actor", q (dec a)), ("counter", q (dec c)), ("count", q "6")]
        (obj [("applied", obj [("values", arr ((g.take 6).map fun d => q (toString d.toNat)))])]))
  -- range with lo > 0 and the empty range
  for (lo, hi) in [((7 : UInt32), (8 : UInt32)), (7, 7), (9, 7), (4294967290, 4294967295)] do
    i := i + 1
    let r := stream 1 1 0 0
    let e : String := match rangeFuel 64 r lo hi with
      | .drawn v f _ => obj [("applied", obj [("value", q (toString v.toNat)), ("fraction", q (toString f.toNat))])]
      | .inconclusive => "{\"inconclusive\":{}}"
      | .emptyRange => failureC "empty-range"
    out := out.push (record (nextId i) "stream-range"
      [("seed", q "1"), ("tag", q "1"), ("a", q "0"), ("b", q "0"), ("lo", q (toString lo.toNat)),
       ("hi", q (toString hi.toNat)), ("fuel", q "64")] e)
  return out.toList

def main (args : List String) : IO UInt32 := do
  match args with
  | ["boundary"] => boundaryLines.forM IO.println; return 0
  | ["rng"] => rngLines.forM IO.println; return 0
  | _ =>
    IO.eprintln "usage: Generate.lean (boundary | rng)"
    return 2
