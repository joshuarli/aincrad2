import Aincrad.Content.Pack

/-!
Postcard layouts and the skipping reader.

A `Ty` is the encoding of a type: what the reader needs to know to find where a value ends.
`Aincrad.Content.Layout` is generated from the Rust definitions (field order and encoding
kind only). Skipping a value checks its framing (varints within their width, booleans 0 or 1,
option tags, enum tags inside the variant list, lengths inside the buffer) and decides
nothing about its meaning.
-/

namespace Aincrad.Content

inductive Ty where
  | u8
  | bool
  /-- A varint of the given width: u16/i16, u32/i32, u64/i64 and the ID newtypes. -/
  | var (bits : Nat)
  | str
  | arr (n : Nat) (t : Ty)
  | opt (t : Ty)
  | vec (t : Ty)
  | tup (ts : List Ty)
  | record (ts : List Ty)
  | enum (variants : List (List Ty))
  /-- A named type of the layout table (recursive types are written by name). -/
  | ref (name : String)

namespace Ty

mutual
/-- The position after one value of the type at `p`, or `none` when the framing is wrong. -/
partial def skip (env : String → Option Ty) (d : ByteArray) : Ty → Nat → Option Nat
  | .u8, p => if p < d.size then some (p + 1) else none
  | .bool, p => if p < d.size && d.get! p < 2 then some (p + 1) else none
  | .var bits, p => (Pack.varint d p bits).map (·.2)
  | .str, p => (Pack.string d p).map (·.2.2)
  | .arr n t, p => skipRepeat env d t n p
  | .opt t, p =>
    if p < d.size then
      match d.get! p with
      | 0 => some (p + 1)
      | 1 => skip env d t (p + 1)
      | _ => none
    else none
  | .vec t, p => do
    let (n, q) ← Pack.varint d p 64
    -- every element of every type of the layouts occupies at least one byte
    if n > d.size then none else skipRepeat env d t n q
  | .tup ts, p => skipSeq env d ts p
  | .record ts, p => skipSeq env d ts p
  | .enum vs, p => do
    let (tag, q) ← Pack.varint d p 32
    let ts ← vs[tag]?
    skipSeq env d ts q
  | .ref n, p => do
    let t ← env n
    skip env d t p

partial def skipSeq (env : String → Option Ty) (d : ByteArray) : List Ty → Nat → Option Nat
  | [], p => some p
  | t :: ts, p => do
    let q ← skip env d t p
    skipSeq env d ts q

partial def skipRepeat (env : String → Option Ty) (d : ByteArray) (t : Ty) : Nat → Nat → Option Nat
  | 0, p => some p
  | n + 1, p => do
    let q ← skip env d t p
    skipRepeat env d t n q
end

end Ty
end Aincrad.Content
