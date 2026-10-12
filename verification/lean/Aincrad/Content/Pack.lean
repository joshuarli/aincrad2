import Aincrad.Content.Schema
import Aincrad.Content.Blake3

/-!
The framing of a pack payload, read from its bytes.

A pack is a 4-byte magic, a little-endian 4-byte format number and, for the story, codex
and telling packs, the 32-byte fingerprint of the world pack they are bound to, followed by
a postcard body. This reader frames the body and reads the leading fields whose encoding
it states completely; the rest of the body is opaque to it. It therefore decides the
header-level faults of a pack (format, magic, truncation) and nothing about the body.

Varints are read as `postcard` reads them: at most ⌈bits/7⌉ bytes, a padded encoding
accepted, a last byte above the type's range refused.
-/

namespace Aincrad.Content.Pack

open Json

def magic : Role → String
  | .world => "A2PK"
  | .battle => "A2BP"
  | .narration => "A2BN"
  | .story => "A2ST"
  | .codex => "A2CX"
  | .telling => "A2TL"
  | _ => ""

/-- Bytes before the body: magic and format, plus the bound fingerprint where there is one. -/
def headerLen : Role → Nat
  | .story | .codex | .telling => 40
  | _ => 8

def hasFingerprint (r : Role) : Bool := headerLen r == 40

/-- The format number at bytes 4..8, if present. -/
def formatOf (d : ByteArray) : Option Nat :=
  if d.size < 8 then none
  else some ((d.get! 4).toNat + 256 * (d.get! 5).toNat + 65536 * (d.get! 6).toNat +
    16777216 * (d.get! 7).toNat)

/-- The header-level refusal of a pack, in the order the loader meets them: the format
number is compared first (whenever eight bytes exist), then magic and truncation. -/
def headerError (r : Role) (d : ByteArray) : Option Err :=
  match formatOf d with
  | some f => if f != r.format then some (.unsupportedPackFormat r)
              else if d.extract 0 4 != (magic r).toUTF8 || d.size < headerLen r then some (.packDecode r)
              else none
  | none => some (.packDecode r)

/-- A varint of `bits` bits at `pos`: its value and the position after it. -/
def varint (d : ByteArray) (pos bits : Nat) : Option (Nat × Nat) :=
  let maxBytes := (bits + 6) / 7
  let lastMax := (2 ^ bits - 1) >>> (7 * (maxBytes - 1))
  let rec go (i p acc : Nat) : Nat → Option (Nat × Nat)
    | 0 => none
    | fuel + 1 =>
      if p ≥ d.size then none
      else
        let b := (d.get! p).toNat
        let acc := acc + (b &&& 0x7F) * 2 ^ (7 * i)
        if b &&& 0x80 == 0 then
          if i == maxBytes - 1 && b > lastMax then none else some (acc, p + 1)
        else go (i + 1) (p + 1) acc fuel
  go 0 pos 0 maxBytes

/-- A length-prefixed string: its length and the position after it. -/
def string (d : ByteArray) (pos : Nat) : Option (Nat × Nat × Nat) := do
  let (len, p) ← varint d pos 64
  if p + len > d.size then none
  pure (len, p, p + len)

/-- What a frame reports of a pack. -/
structure Frame where
  role : Role
  magic : String
  format : Nat
  fingerprint : Option String
  bodyBytes : Nat
  /-- The first top-level container of the body: its field and element count. -/
  lead : Option (String × Nat)
  /-- Further leading fields this reader states, as object members. -/
  extra : List (String × JV)
  deriving Repr

private def num (n : Nat) : JV := .int n

/-- Leading fields of the world pack body: the retired-ID list, and when it is empty the
pack's name, format and source count. -/
private def worldLead (d : ByteArray) (at_ : Nat) : Option (String × Nat) × List (String × JV) :=
  match varint d at_ 64 with
  | none => (none, [])
  | some (n, p) =>
    if n != 0 then (some ("retired", n), [])
    else
      let more : Option (List (String × JV)) := do
        let (len, a, b) ← string d p
        let (fmt, q) ← varint d b 32
        let (srcs, _) ← varint d q 64
        pure [("meta_format", JV.str (toString fmt)), ("meta_name_bytes", num len),
          ("meta_name_blake3", JV.str (Blake3.hex (d.extract a b))), ("meta_source_count", JV.str (toString srcs))]
      (some ("retired", 0), more.getD [])

/-- The battle pack opens with two fixed records of integers (an 8-bit field and five
16-bit varints; thirty-three fields of 8-bit, 16-bit and 32-bit kinds) and then the
`work` list. Kinds: 0 raw byte, 16 and 32 varint widths. -/
private def battleKinds : List Nat :=
  [0, 16, 16, 16, 16, 16,
   32, 32, 32, 32, 32, 32, 32, 32, 0, 32, 32, 32, 0, 32, 32, 32, 32, 16, 32, 32, 32, 32, 32, 32,
   16, 32, 32, 32, 32, 32, 16, 16, 16]

private def skipKinds (d : ByteArray) (p : Nat) : List Nat → Option Nat
  | [] => some p
  | 0 :: ks => if p < d.size then skipKinds d (p + 1) ks else none
  | k :: ks => do
    let (_, q) ← varint d p k
    skipKinds d q ks

private def battleLead (d : ByteArray) (at_ : Nat) : Option (String × Nat) := do
  let p ← skipKinds d at_ battleKinds
  let (n, _) ← varint d p 64
  pure ("work", n)

/-- Name, source list and the bound battle fingerprint of the narration pack. -/
private def narrationLead (d : ByteArray) (at_ : Nat) :
    Option (String × Nat) × List (String × JV) :=
  let r : Option ((String × Nat) × List (String × JV)) := do
    let (nameLen, _, p) ← string d at_
    let (count, p) ← varint d p 64
    if count > (d.size - p) / 33 then none
    let rec skip (p : Nat) : Nat → Option Nat
      | 0 => some p
      | k + 1 => do
        let (_, _, q) ← string d p
        if q + 32 > d.size then none
        skip (q + 32) k
    let q ← skip p count
    if q + 32 > d.size then none
    pure (("sources", count), [("battle_fingerprint", JV.str (Blake3.toHex (d.extract q (q + 32)))),
      ("name_bytes", num nameLen)])
  match r with
  | some (lead, extra) => (some lead, extra)
  | none => (none, [])

/-- The frame of a pack whose header has already been accepted. -/
def frame (r : Role) (d : ByteArray) : Frame :=
  let h := headerLen r
  let fingerprint :=
    if hasFingerprint r then some (Blake3.toHex (d.extract 8 40)) else none
  let (lead, extra) : Option (String × Nat) × List (String × JV) :=
    match r with
    | .world => worldLead d h
    | .battle => (battleLead d h, [])
    | .narration => narrationLead d h
    | .story => ((varint d h 64).map fun (n, _) => ("domains", n), [])
    | .codex => ((varint d h 64).map fun (n, _) => ("items", n), [])
    | .telling => ((varint d h 64).map fun (n, _) => ("templates", n), [])
    | _ => (none, [])
  { role := r, magic := magic r, format := r.format, fingerprint, bodyBytes := d.size - h, lead, extra }

end Aincrad.Content.Pack
