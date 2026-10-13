/-!
The restricted JSON of a release: a strict reader and the canonical encoder.

The reader states what the production reader (`serde_json` behind a duplicate-key
pre-pass) accepts: standard JSON syntax, whitespace limited to space, tab, line feed
and carriage return, strings validated as UTF-8 with escapes decoded (a lone surrogate
escape is refused), no floating-point number anywhere, nesting below 128 containers,
duplicate object keys refused after escape decoding, and nothing but whitespace after
the value. Faults are reported in document order.

The encoder is the canonical form of the release identity inputs: object members in
UTF-16 code-unit order of their keys, no whitespace, integers only and only within
±(2^53 − 1), strings escaped as `serde_json` escapes them.
-/

namespace Aincrad.Content.Json

/-- A JSON value of the restricted domain. Numbers are integers: a token with a
fraction or exponent is a fault of the reader, so the value type has no real. -/
inductive JV where
  | null
  | bool (b : Bool)
  | int (n : Int)
  | str (s : String)
  | arr (xs : List JV)
  | obj (ms : List (String × JV))
  deriving Inhabited, Repr

/-- The first fault of a document. -/
inductive Fault where
  | syntax
  | duplicate (key : String)
  deriving Repr, DecidableEq

abbrev Parse := Except Fault

/-! ### Reading -/

def skipWs (d : ByteArray) (i : Nat) : Nat :=
  let rec go (fuel i : Nat) : Nat :=
    match fuel with
    | 0 => i
    | fuel + 1 =>
      if i < d.size then
        let c := d.get! i
        if c == 32 || c == 9 || c == 10 || c == 13 then go fuel (i + 1) else i
      else i
  go (d.size + 1) i

private def hexVal (c : UInt8) : Option Nat :=
  if 48 ≤ c && c ≤ 57 then some (c.toNat - 48)
  else if 97 ≤ c && c ≤ 102 then some (c.toNat - 87)
  else if 65 ≤ c && c ≤ 70 then some (c.toNat - 55)
  else none

private def hex4 (d : ByteArray) (i : Nat) : Option Nat := do
  if i + 4 > d.size then none
  let a ← hexVal (d.get! i)
  let b ← hexVal (d.get! (i + 1))
  let c ← hexVal (d.get! (i + 2))
  let e ← hexVal (d.get! (i + 3))
  pure (a * 4096 + b * 256 + c * 16 + e)

/-- Appends the UTF-8 encoding of a scalar value. -/
private def pushUtf8 (buf : ByteArray) (cp : Nat) : ByteArray :=
  if cp < 0x80 then buf.push cp.toUInt8
  else if cp < 0x800 then
    (buf.push (0xC0 ||| (cp >>> 6)).toUInt8).push (0x80 ||| (cp &&& 0x3F)).toUInt8
  else if cp < 0x10000 then
    ((buf.push (0xE0 ||| (cp >>> 12)).toUInt8).push (0x80 ||| ((cp >>> 6) &&& 0x3F)).toUInt8).push
      (0x80 ||| (cp &&& 0x3F)).toUInt8
  else
    (((buf.push (0xF0 ||| (cp >>> 18)).toUInt8).push (0x80 ||| ((cp >>> 12) &&& 0x3F)).toUInt8).push
      (0x80 ||| ((cp >>> 6) &&& 0x3F)).toUInt8).push (0x80 ||| (cp &&& 0x3F)).toUInt8

/-- A string body starting after its opening quote: the decoded text and the position
after the closing quote. -/
private def readString (d : ByteArray) (start : Nat) : Parse (String × Nat) :=
  let rec go (fuel i : Nat) (buf : ByteArray) : Parse (String × Nat) :=
    match fuel with
    | 0 => .error .syntax
    | fuel + 1 =>
      if i ≥ d.size then .error .syntax
      else
        let c := d.get! i
        if c == 34 then
          match String.fromUTF8? buf with
          | some s => .ok (s, i + 1)
          | none => .error .syntax
        else if c < 0x20 then .error .syntax
        else if c == 92 then
          if i + 1 ≥ d.size then .error .syntax
          else
            let e := d.get! (i + 1)
            if e == 34 then go fuel (i + 2) (buf.push 34)
            else if e == 92 then go fuel (i + 2) (buf.push 92)
            else if e == 47 then go fuel (i + 2) (buf.push 47)
            else if e == 98 then go fuel (i + 2) (buf.push 8)
            else if e == 102 then go fuel (i + 2) (buf.push 12)
            else if e == 110 then go fuel (i + 2) (buf.push 10)
            else if e == 114 then go fuel (i + 2) (buf.push 13)
            else if e == 116 then go fuel (i + 2) (buf.push 9)
            else if e == 117 then
              match hex4 d (i + 2) with
              | none => .error .syntax
              | some n =>
                if 0xD800 ≤ n && n < 0xDC00 then
                  if i + 7 < d.size && d.get! (i + 6) == 92 && d.get! (i + 7) == 117 then
                    match hex4 d (i + 8) with
                    | some m =>
                      if 0xDC00 ≤ m && m < 0xE000 then
                        go fuel (i + 12) (pushUtf8 buf (0x10000 + ((n - 0xD800) <<< 10) + (m - 0xDC00)))
                      else .error .syntax
                    | none => .error .syntax
                  else .error .syntax
                else if 0xDC00 ≤ n && n < 0xE000 then .error .syntax
                else go fuel (i + 6) (pushUtf8 buf n)
            else .error .syntax
        else go fuel (i + 1) (buf.push c)
  go (d.size + 1) start ByteArray.empty

private def isDigit (c : UInt8) : Bool := 48 ≤ c && c ≤ 57

private def digitsEnd (d : ByteArray) (i : Nat) : Nat :=
  let rec go (fuel i : Nat) : Nat :=
    match fuel with
    | 0 => i
    | fuel + 1 => if i < d.size && isDigit (d.get! i) then go fuel (i + 1) else i
  go (d.size + 1) i

/-- An integer token. A fraction, an exponent, a negative zero, a malformed number or a
value outside `i64`/`u64` is a fault: the production reader turns the last into a float that its
duplicate pre-pass refuses. -/
private def readNumber (d : ByteArray) (i : Nat) : Parse (Int × Nat) := do
  let neg := d.get! i == 45
  let j := if neg then i + 1 else i
  if j ≥ d.size then throw .syntax
  let c := d.get! j
  let k :=
    if c == 48 then j + 1
    else if 49 ≤ c && c ≤ 57 then digitsEnd d j
    else j
  if k == j then throw .syntax
  if c == 48 && k < d.size && isDigit (d.get! k) then throw .syntax
  if k < d.size && (d.get! k == 46 || d.get! k == 101 || d.get! k == 69) then throw .syntax
  let mag : Nat := (d.extract j k).foldl (fun a b => a * 10 + (b.toNat - 48)) 0
  let v : Int := if neg then -(mag : Int) else mag
  if v < -(2 ^ 63) || v > 2 ^ 64 - 1 then throw .syntax
  -- serde_json reads `-0` as a floating-point number, which the duplicate pre-pass refuses
  if neg && mag == 0 then throw .syntax
  pure (v, k)

private def literal (d : ByteArray) (i : Nat) (word : String) : Bool :=
  let w := word.toUTF8
  d.size ≥ i + w.size && d.extract i (i + w.size) == w

/-- The first reason an object key is refused: a key already present. The check runs
when the key has been read and before its value is, so a repeated key is reported
before any later fault. -/
def checkFresh (seen : Array (String × JV)) (key : String) : Parse Unit :=
  if seen.any (·.1 == key) then .error (.duplicate key) else .ok ()

mutual
partial def readValue (d : ByteArray) (i depth : Nat) : Parse (JV × Nat) := do
  let i := skipWs d i
  if i ≥ d.size then throw .syntax
  let c := d.get! i
  if c == 123 then
    if depth + 1 ≥ 128 then throw .syntax
    readObject d (i + 1) (depth + 1)
  else if c == 91 then
    if depth + 1 ≥ 128 then throw .syntax
    readArray d (i + 1) (depth + 1)
  else if c == 34 then
    let (s, j) ← readString d (i + 1)
    pure (.str s, j)
  else if c == 45 || isDigit c then
    let (n, j) ← readNumber d i
    pure (.int n, j)
  else if c == 116 && literal d i "true" then pure (.bool true, i + 4)
  else if c == 102 && literal d i "false" then pure (.bool false, i + 5)
  else if c == 110 && literal d i "null" then pure (.null, i + 4)
  else throw .syntax

partial def readArray (d : ByteArray) (i depth : Nat) : Parse (JV × Nat) := do
  let j := skipWs d i
  if j < d.size && d.get! j == 93 then return (.arr [], j + 1)
  let mut items : Array JV := #[]
  let mut p := j
  repeat
    let (v, k) ← readValue d p depth
    items := items.push v
    let k := skipWs d k
    if k < d.size && d.get! k == 44 then p := k + 1
    else if k < d.size && d.get! k == 93 then return (.arr items.toList, k + 1)
    else throw .syntax
  throw .syntax

partial def readObject (d : ByteArray) (i depth : Nat) : Parse (JV × Nat) := do
  let j := skipWs d i
  if j < d.size && d.get! j == 125 then return (.obj [], j + 1)
  let mut members : Array (String × JV) := #[]
  let mut p := j
  repeat
    let q := skipWs d p
    unless q < d.size && d.get! q == 34 do throw .syntax
    let (key, k) ← readString d (q + 1)
    checkFresh members key
    let k := skipWs d k
    unless k < d.size && d.get! k == 58 do throw .syntax
    let (v, k2) ← readValue d (k + 1) depth
    members := members.push (key, v)
    let k2 := skipWs d k2
    if k2 < d.size && d.get! k2 == 44 then p := k2 + 1
    else if k2 < d.size && d.get! k2 == 125 then return (.obj members.toList, k2 + 1)
    else throw .syntax
  throw .syntax
end

/-- A whole document: one value, then only whitespace. -/
def parse (d : ByteArray) : Parse JV :=
  match readValue d 0 0 with
  | .error e => .error e
  | .ok (v, i) => if skipWs d i < d.size then .error .syntax else .ok v

/-- Acceptance consumes the input: after the one value only whitespace remains. -/
theorem parse_whole_document (d : ByteArray) (v : JV) (h : parse d = .ok v) :
    ∃ i, readValue d 0 0 = .ok (v, i) ∧ ¬ skipWs d i < d.size := by
  unfold parse at h
  split at h
  · simp at h
  · rename_i v' i hr
    split at h
    · simp at h
    · rename_i hn
      cases h
      exact ⟨i, hr, hn⟩

theorem checkFresh_ok_iff (seen : Array (String × JV)) (key : String) :
    checkFresh seen key = .ok () ↔ key ∉ seen.toList.map (·.1) := by
  unfold checkFresh
  by_cases h : seen.any (·.1 == key) = true
  · rw [if_pos h]
    constructor
    · intro hh; cases hh
    · intro hn
      exfalso; apply hn
      simp only [Array.any_eq_true] at h
      obtain ⟨i, hi, hk⟩ := h
      exact List.mem_map.2 ⟨seen[i], by simp, by simpa using hk⟩
  · rw [if_neg h]
    constructor
    · intro _ hmem
      obtain ⟨e, he, rfl⟩ := List.mem_map.1 hmem
      apply h
      simp only [Array.any_eq_true]
      obtain ⟨i, hi, rfl⟩ := Array.mem_iff_getElem.1 (Array.mem_toList_iff.1 he)
      exact ⟨i, hi, by simp⟩
    · intro _; rfl

/-- Object members as the reader accumulates them: each key is checked against the keys
already present before its value is read. -/
def buildMembers : List (String × JV) → List (String × JV) → Parse (List (String × JV))
  | seen, [] => .ok seen
  | seen, (k, v) :: rest =>
    if seen.any (·.1 == k) then .error (.duplicate k) else buildMembers (seen ++ [(k, v)]) rest

theorem buildMembers_nodup (kvs : List (String × JV)) :
    ∀ (seen out : List (String × JV)), (seen.map (·.1)).Nodup →
      buildMembers seen kvs = .ok out → (out.map (·.1)).Nodup := by
  induction kvs with
  | nil => intro seen out hn h; simp [buildMembers] at h; subst h; exact hn
  | cons kv rest ih =>
    intro seen out hn h
    obtain ⟨k, v⟩ := kv
    unfold buildMembers at h
    by_cases hd : seen.any (·.1 == k) = true
    · rw [if_pos hd] at h; cases h
    · rw [if_neg hd] at h
      apply ih _ _ _ h
      have hk : k ∉ seen.map (·.1) := by
        intro hmem
        obtain ⟨e, he, rfl⟩ := List.mem_map.1 hmem
        exact hd (List.any_eq_true.2 ⟨e, he, by simp⟩)
      simp only [List.map_append, List.map_cons, List.map_nil]
      rw [List.nodup_append]
      refine ⟨hn, List.nodup_cons.2 ⟨by simp, List.nodup_nil⟩, ?_⟩
      intro a ha b hb
      simp at hb; subst hb
      intro hab; subst hab; exact hk ha

/-! ### Canonical encoding -/

/-- The UTF-16 code units of one character. -/
def unitsOf (c : Char) : List Nat :=
  let n := c.toNat
  if n < 0x10000 then [n] else [0xD800 + (n - 0x10000) / 1024, 0xDC00 + (n - 0x10000) % 1024]

/-- The UTF-16 code units of a string. -/
def utf16 (s : String) : List Nat := s.toList.flatMap unitsOf

/-- Lexicographic order on code-unit sequences. -/
def unitsLt : List Nat → List Nat → Bool
  | [], [] => false
  | [], _ :: _ => true
  | _ :: _, [] => false
  | a :: as, b :: bs => if a < b then true else if b < a then false else unitsLt as bs

/-- Key order of canonical objects: strictly increasing UTF-16 code units. -/
def keyLt (a b : String) : Bool := unitsLt (utf16 a) (utf16 b)

def hexLower : Array Char := "0123456789abcdef".toList.toArray

/-- One character of a string literal as `serde_json` writes it: the two quote and
backslash escapes, the five short control escapes, `\u00xx` for the other controls,
everything else (including U+007F) raw. -/
def escapeChar (c : Char) : List Char :=
  let n := c.toNat
  if c == '"' then ['\\', '"']
  else if c == '\\' then ['\\', '\\']
  else if n == 8 then ['\\', 'b']
  else if n == 9 then ['\\', 't']
  else if n == 10 then ['\\', 'n']
  else if n == 12 then ['\\', 'f']
  else if n == 13 then ['\\', 'r']
  else if n < 0x20 then ['\\', 'u', '0', '0', hexLower[n / 16]!, hexLower[n % 16]!]
  else [c]

def encodeString (s : String) : List Char :=
  ['"'] ++ s.toList.flatMap escapeChar ++ ['"']

/-- The largest integer magnitude an identity input may carry. -/
def safeMax : Int := 2 ^ 53 - 1

def encodeInt (n : Int) : List Char := (toString n).toList

/-- Members ordered by key. The sort is stable and the keys of a duplicate-free object
are distinct, so the result is then unique. -/
def sortByKey (kvs : List (String × α)) : List (String × α) :=
  kvs.mergeSort fun a b => !keyLt b.1 a.1

/-- Parts separated by commas. -/
def joinComma : List (List Char) → List Char
  | [] => []
  | [p] => p
  | p :: ps => p ++ ',' :: joinComma ps

/-- A member as written: the escaped key, a colon, the value's text. -/
def renderPair (kv : String × List Char) : List Char := encodeString kv.1 ++ ':' :: kv.2

mutual
/-- The canonical text of a value, or `none` when it holds an integer outside the safe
domain. Duplicate keys are not diagnosed here: the reader refuses them first. -/
def encode : JV → Option (List Char)
  | .null => some ['n', 'u', 'l', 'l']
  | .bool true => some ['t', 'r', 'u', 'e']
  | .bool false => some ['f', 'a', 'l', 's', 'e']
  | .int n => if -safeMax ≤ n ∧ n ≤ safeMax then some (encodeInt n) else none
  | .str s => some (encodeString s)
  | .arr xs => (encodeElems xs).map fun ps => '[' :: (joinComma ps ++ [']'])
  | .obj ms =>
    (encodeMembers ms).map fun kvs => '{' :: (joinComma ((sortByKey kvs).map renderPair) ++ ['}'])

def encodeElems : List JV → Option (List (List Char))
  | [] => some []
  | v :: vs =>
    match encode v, encodeElems vs with
    | some a, some r => some (a :: r)
    | _, _ => none

def encodeMembers : List (String × JV) → Option (List (String × List Char))
  | [] => some []
  | (k, v) :: rest =>
    match encode v, encodeMembers rest with
    | some a, some r => some ((k, a) :: r)
    | _, _ => none
end

/-- Canonical bytes. -/
def canonical (v : JV) : Option ByteArray :=
  (encode v).map fun cs => (String.ofList cs).toUTF8

end Aincrad.Content.Json
