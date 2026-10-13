import Aincrad.Oracle.Registry
import Aincrad.Foundation

/-!
The foundation operations, answered by the model of `Aincrad.Foundation`. Nothing here
computes an answer of its own: each entry decodes its arguments, calls the model and
names the outcome with the same class tokens the adapter uses.
-/

namespace Aincrad.Oracle.Ops.Foundation

open Aincrad.Semantics Aincrad.Foundation

/-! ### Argument decoding -/

private def parseDec (lo hi : Int) (s : String) : P Int := do
  let digits := if s.startsWith "-" then (s.drop 1).toString else s
  let wellFormed :=
    match digits.toList with
    | ['0'] => s == "0"
    | c :: rest => ('1' ≤ c && c ≤ '9') && rest.all Char.isDigit
    | [] => false
  unless wellFormed && digits.length ≤ 30 do throw .malformedNumber
  match s.toInt? with
  | none => throw .malformedNumber
  | some n => if lo ≤ n && n ≤ hi then return n else throw .outOfRange

private inductive Kind where
  | int (lo hi : Int)
  | word (words : List String)

private def i64 : Kind := .int (-(2 ^ 63)) (2 ^ 63 - 1)
private def u64 : Kind := .int 0 (2 ^ 64 - 1)
private def i32 : Kind := .int (-(2 ^ 31)) (2 ^ 31 - 1)
private def u32 : Kind := .int 0 (2 ^ 32 - 1)
private def u16 : Kind := .int 0 65535
private def i16 : Kind := .int (-32768) 32767

private abbrev Spec := List (String × Kind)

/-- Decodes the object by its spec; a word argument is its index in the list. -/
private def decodeSpec (spec : Spec) (args : J) : P (List Int) := do
  let J.obj ms := args | throw .wrongType
  keysExact ms (spec.map (·.1))
  let rec go : Spec → List (String × J) → P (List Int)
    | [], _ => pure []
    | (_, k) :: ks, (_, v) :: vs => do
      let J.str s := v | throw .wrongType
      let n ← match k with
        | .int lo hi => parseDec lo hi s
        | .word ws => match ws.findIdx? (· == s) with
          | some i => pure (Int.ofNat i)
          | none => throw .outOfRange
      return n :: (← go ks vs)
    | _, [] => pure []
  go spec ms

private def str (n : Int) : J := .str (toString n)
private def value (n : Int) : ResultClass := .applied (.obj [("value", str n)])
private def fieldsOf (xs : List (String × Int)) : ResultClass :=
  .applied (.obj (xs.map fun (k, v) => (k, str v)))

private def op (name : String) (spec : Spec) (f : List Int → ResultClass) : OpEntry :=
  { name, run := fun args => do return f (← decodeSpec spec args) }

/-! ### Outcome naming -/

private def ceilClass : CeilFailure → String
  | .domainViolated => "domain-violated"
  | .divisorNotPositive => "divisor-not-positive"

private def arithClass : ArithFailure → String
  | .divisorNotPositive => "divisor-not-positive"
  | .productOverflow => "product-overflow"
  | .quotientOverflow => "quotient-overflow"

private def liftArith : ArithOutcome → ResultClass
  | .applied v => value v
  | .refused .quotientOverflow => .refused "quotient-overflow"
  | .yielded => .yielded
  | .ended => .ended
  | .integrityFailure f => .integrityFailure (arithClass f)

private def liftCeil : CeilOutcome → ResultClass
  | .applied v => value v
  | .integrityFailure f => .integrityFailure (ceilClass f)
  | .refused e => nomatch e
  | .yielded => .yielded
  | .ended => .ended

private def liftDecode : DecodeOutcome → ResultClass
  | .applied v => value v
  | .refused .outOfRange => .refused "out-of-range"
  | .integrityFailure e => nomatch e
  | .yielded => .yielded
  | .ended => .ended

private def liftInstant : InstantOutcome → ResultClass
  | .applied i => fieldsOf [("minute", i.minute), ("subminute_millis", i.sub)]
  | .refused .subminuteOutOfRange => .refused "subminute-out-of-range"
  | .refused .fineClockOverflow => .refused "fine-clock-overflow"
  | .refused .timelineOverflow => .refused "timeline-overflow"
  | .refused .tickNotPositive => .refused "tick-not-positive"
  | .refused .horizonPrecedesAnchor => .refused "horizon-precedes-anchor"
  | .refused .tickHorizonOverflow => .refused "tick-horizon-overflow"
  | .integrityFailure e => nomatch e
  | .yielded => .yielded
  | .ended => .ended

/-- `mul_pm(x, Permille)`: the narrow floor product by 1000 narrowed to `i32`. -/
private def mulPmModel (x p : Int) : ResultClass :=
  match mulDiv x p 1000 with
  | .applied q => if FitsI32 q then value q else .integrityFailure "narrowing-overflow"
  | _ => .integrityFailure "product-overflow"

/-- `lerp(a, b, Permille)`: `a` plus the floor fraction of `b - a`, narrowed to `i32`. -/
private def lerpModel (a b t : Int) : ResultClass :=
  match mulDiv (b - a) t 1000 with
  | .applied d => if FitsI32 (a + d) then value (a + d) else .integrityFailure "narrowing-overflow"
  | _ => .integrityFailure "product-overflow"

/-- `pm`: the narrow floor product by 1000, narrowed to `i32` with a named failure. -/
private def pmModel (v p : Int) : ResultClass :=
  match mulDiv v p 1000 with
  | .applied q => if FitsI32 q then value q else .integrityFailure "narrowing-overflow"
  | _ => .integrityFailure "product-overflow"

private def shareModel (v w : Int) : ResultClass :=
  if w ≤ 0 then value 0
  else match mulDiv v 1000 w with
    | .applied q => if FitsI32 q then value q else .integrityFailure "narrowing-overflow"
    | _ => .integrityFailure "product-overflow"

/-! ### Curves -/

private def decodePoint : J → P (Int × Int)
  | .arr [.str x, .str y] => do
    let lo := -(2 ^ 31 : Int); let hi := 2 ^ 31 - 1
    return (← parseDec lo hi x, ← parseDec lo hi y)
  | _ => throw .wrongType

private def curveEntry : OpEntry :=
  { name := "curve-eval"
    run := fun args => do
      let J.obj ms := args | throw .wrongType
      keysExact ms ["points", "x"]
      let [(_, J.arr items), (_, J.str xs)] := ms | throw .wrongType
      let mut pts : List (Int × Int) := []
      for it in items do
        pts := pts ++ [← decodePoint it]
      if pts.length > 16 then throw .outOfRange
      let x ← parseDec (-(2 ^ 31)) (2 ^ 31 - 1) xs
      if curveValid pts then
        match curveEval pts x with
        | some v => return value v
        | none => return .integrityFailure "mul-div-or-narrowing"
      else return .refused "curve-invalid" }

/-! ### Bounded sequences -/

private def capacities : List Int := [0, 1, 2, 3, 4, 6, 7, 8, 16, 32, 47, 48, 49, 63, 64]

private def capLen : Spec := [("capacity", .int 0 64), ("length", .int 0 65)]

private def vecOp (name : String) (guard : Int → Int → Bool)
    (f : Nat → Nat → ResultClass) : OpEntry :=
  { name, run := fun args => do
      let vs ← decodeSpec capLen args
      let [cap, len] := vs | throw .wrongType
      unless capacities.contains cap && guard cap len do throw .outOfRange
      return f cap.toNat len.toNat }

private def vecClass : VecOutcome Nat → ResultClass
  | .applied l => fieldsOf [("length", l.length)]
  | .refused (.pushRejected _) => .refused "push-rejected"
  | .refused (.tooLong _) => .refused "too-long"
  | .integrityFailure .capacityExceeded => .integrityFailure "capacity-exceeded"
  | .integrityFailure .indexOutOfBounds => .integrityFailure "index-out-of-bounds"
  | .yielded => .yielded
  | .ended => .ended

/-! ### Streams -/

private def u64v (n : Int) : UInt64 := UInt64.ofNat n.toNat
private def u32v (n : Int) : UInt32 := UInt32.ofNat n.toNat

private def tupleSpec : Spec := [("seed", u64), ("tag", u64), ("a", u64), ("b", u64)]

private def openStream (vs : List Int) : Pcg32 :=
  match vs with
  | s :: t :: a :: b :: _ => stream (u64v s) (u64v t) (u64v a) (u64v b)
  | _ => stream 0 0 0 0

private def listJ (xs : List UInt32) : J := .arr (xs.map fun d => .str (toString d.toNat))

private def rangeAnswer (fuel : Nat) (r : Pcg32) (lo hi : UInt32) : ResultClass :=
  match rangeFuel fuel r lo hi with
  | .drawn v f r' =>
    let k := ((List.range (fuel + 1)).find? fun k => Pcg32.advance k r == r').getD 0
    fieldsOf [("value", v.toNat), ("fraction", f.toNat), ("raw_draws", k)]
  | .inconclusive => .unsupported "range-fuel-exhausted"
  | .emptyRange => .integrityFailure "empty-range"

/-- The battle crate's stream: `BATTLE_SPACE | tag` over the same key function. -/
private def battleStream (seed : UInt64) (tag : Nat) (actor counter : UInt64) : Pcg32 :=
  stream seed (UInt64.ofNat (battleSpace ||| tag)) actor counter

/-- The recorded table's entry, or `absent` past its end. -/
private def tagEntry (space : Nat) (index : Nat) : ResultClass :=
  let table := if space == 0 then worldTags else battleTags
  match table[index - 1]? with
  | some (name, d) =>
    .applied (.obj [("name", .str name), ("discriminant", str d)])
  | none => .refused "absent"

def entries : List OpEntry :=
  [ op "mul-div-wide-u64" [("a", i64), ("b", i64), ("c", u64)] fun
      | [a, b, c] => liftArith (mulDivWideU64 a b c)
      | _ => .integrityFailure "arity"
  , op "ceil-div" [("a", i64), ("b", i64)] fun
      | [a, b] => liftCeil (ceilDiv a b)
      | _ => .integrityFailure "arity"
  , op "ceil-div-u64" [("a", u64), ("b", u64)] fun
      | [a, b] => liftCeil (ceilDivU64 a b)
      | _ => .integrityFailure "arity"
  , op "scaled" [("ticks", u32), ("rate_permille", u32)] fun
      | [t, r] => match scaled t r with
        | .applied v => value v
        | .integrityFailure .rateNotPositive => .integrityFailure "rate-not-positive"
        | .integrityFailure .durationOverflow => .integrityFailure "duration-overflow"
        | .refused e => nomatch e
        | .yielded => .yielded
        | .ended => .ended
      | _ => .integrityFailure "arity"
  , op "pm" [("value", i32), ("permille", i32)] fun
      | [v, p] => pmModel v p
      | _ => .integrityFailure "arity"
  , op "share" [("value", i32), ("whole", i32)] fun
      | [v, w] => shareModel v w
      | _ => .integrityFailure "arity"
  , op "mul-pm" [("x", i32), ("p", .int 0 1000)] fun
      | [x, p] => mulPmModel x p
      | _ => .integrityFailure "arity"
  , op "lerp" [("a", i32), ("b", i32), ("t", .int 0 1000)] fun
      | [a, b, t] => lerpModel a b t
      | _ => .integrityFailure "arity"
  , op "permille-new" [("v", i32)] fun
      | [v] => value (permilleNew v)
      | _ => .integrityFailure "arity"
  , op "signed-new" [("v", i32)] fun
      | [v] => value (signedNew v)
      | _ => .integrityFailure "arity"
  , op "permille-decode" [("v", u16)] fun
      | [v] => liftDecode (permilleDecode v)
      | _ => .integrityFailure "arity"
  , op "signed-decode" [("v", i16)] fun
      | [v] => liftDecode (signedDecode v)
      | _ => .integrityFailure "arity"
  , op "score-add" [("a", i32), ("b", i32)] fun
      | [a, b] => value (scoreAdd a b)
      | _ => .integrityFailure "arity"
  , curveEntry
  , op "plus-minutes" [("t", u32), ("m", u32)] fun
      | [t, m] => match plusMinutes t m with
        | .applied v => value v
        | .integrityFailure .simulationTimeOverflow => .integrityFailure "simulation-time-overflow"
        | .refused e => nomatch e
        | .yielded => .yielded
        | .ended => .ended
      | _ => .integrityFailure "arity"
  , op "sim-day" [("t", u32)] fun
      | [t] => value (simDay t)
      | _ => .integrityFailure "arity"
  , op "sim-minute-of-day" [("t", u32)] fun
      | [t] => value (simMinuteOfDay t)
      | _ => .integrityFailure "arity"
  , op "instant-new" [("minute", u32), ("subminute_millis", u16)] fun
      | [m, s] => liftInstant (instantNew m s)
      | _ => .integrityFailure "arity"
  , op "instant-decode" [("minute", u32), ("subminute_millis", u16)] fun
      | [m, s] => liftInstant (instantNew m s)
      | _ => .integrityFailure "arity"
  , op "instant-add-millis"
      [("minute", u32), ("subminute_millis", u16), ("stored", .word ["literal", "constructed"]),
       ("millis", u32)] fun
      | [m, s, w, ms] =>
        if w == 0 then liftInstant (checkedAddMillis ⟨m, s⟩ ms)
        else match instantNew m s with
          | .applied i => liftInstant (checkedAddMillis i ms)
          | other => liftInstant other
      | _ => .integrityFailure "arity"
  , vecOp "fixed-vec-try-from" (fun _ _ => true) fun cap len =>
      vecClass (tryFromVec cap (List.range len))
  , vecOp "fixed-vec-push-all" (fun _ _ => true) fun cap len =>
      vecClass (fromItems cap (List.range len))
  , vecOp "fixed-vec-try-push" (fun cap len => len ≤ cap) fun cap len =>
      vecClass (tryPush cap (List.range len) 0)
  , op "splitmix64" [("x", u64)] fun
      | [x] => value (splitmix64 (u64v x)).toNat
      | _ => .integrityFailure "arity"
  , op "stream-key" tupleSpec fun
      | [s, t, a, b] => value (streamKey (u64v s) (u64v t) (u64v a) (u64v b)).toNat
      | _ => .integrityFailure "arity"
  , op "pcg-seed-draws" [("init_state", u64), ("init_seq", u64), ("count", .int 0 64)] fun
      | [st, sq, n] =>
        let g := Pcg32.new (u64v st) (u64v sq)
        .applied (.obj [("inc", str g.inc.toNat), ("values", listJ (g.take n.toNat))])
      | _ => .integrityFailure "arity"
  , op "stream-draws" (tupleSpec ++ [("count", .int 0 64)]) fun vs =>
      match vs.getLast? with
      | some n => .applied (.obj [("values", listJ ((openStream vs).take n.toNat))])
      | none => .integrityFailure "arity"
  , op "stream-range" (tupleSpec ++ [("lo", u32), ("hi", u32), ("fuel", .int 0 4096)]) fun
      | [s, t, a, b, lo, hi, fuel] =>
        rangeAnswer fuel.toNat (openStream [s, t, a, b]) (u32v lo) (u32v hi)
      | _ => .integrityFailure "arity"
  , op "stream-roll" (tupleSpec ++ [("permille", .int 0 1000)]) fun
      | [s, t, a, b, p] =>
        let hit := ((openStream [s, t, a, b]).roll (u64v p)).1
        .applied (.obj [("value", .str (toString hit))])
      | _ => .integrityFailure "arity"
  , op "rng-tag-entry" [("space", .word ["world", "battle"]), ("index", .int 1 64)] fun
      | [sp, i] => tagEntry sp.toNat i.toNat
      | _ => .integrityFailure "arity"
  , op "battle-stream-draws"
      [("seed", u64), ("tag", .int 1 9), ("actor", u64), ("counter", u64), ("count", .int 0 64)] fun
      | [s, t, a, c, n] =>
        .applied (.obj [("values", listJ ((battleStream (u64v s) t.toNat (u64v a) (u64v c)).take n.toNat))])
      | _ => .integrityFailure "arity" ]

end Aincrad.Oracle.Ops.Foundation
