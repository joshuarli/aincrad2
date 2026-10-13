/-!
BLAKE3 over a byte array, written from the published specification (default mode,
unkeyed, 32-byte output).

This is an executable reader component, not a proof object: the model treats the hash
as an abstract function and states the assumption it needs by name
(`Aincrad.Content.Hash.CollisionResistant`). The agreement of this implementation with
the production hash is checked by known-answer vectors at run time and by the digests
of every retained release payload.
-/

namespace Aincrad.Content.Blake3

private def iv : Array UInt32 :=
  #[0x6A09E667, 0xBB67AE85, 0x3C6EF372, 0xA54FF53A, 0x510E527F, 0x9B05688C, 0x1F83D9AB, 0x5BE0CD19]

private def perm : Array Nat := #[2, 6, 3, 10, 7, 0, 4, 13, 1, 11, 12, 5, 9, 14, 15, 8]

private def chunkStart : UInt32 := 1
private def chunkEnd : UInt32 := 2
private def parentFlag : UInt32 := 4
private def rootFlag : UInt32 := 8

@[inline] private def rotr (x : UInt32) (n : UInt32) : UInt32 := (x >>> n) ||| (x <<< (32 - n))

@[inline] private def g (s : Array UInt32) (a b c d : Nat) (mx my : UInt32) : Array UInt32 :=
  let sa := s[a]!; let sb := s[b]!; let sc := s[c]!; let sd := s[d]!
  let sa := sa + sb + mx
  let sd := rotr (sd ^^^ sa) 16
  let sc := sc + sd
  let sb := rotr (sb ^^^ sc) 12
  let sa := sa + sb + my
  let sd := rotr (sd ^^^ sa) 8
  let sc := sc + sd
  let sb := rotr (sb ^^^ sc) 7
  ((((s.set! a sa).set! b sb).set! c sc).set! d sd)

private def roundFn (s : Array UInt32) (m : Array UInt32) : Array UInt32 :=
  let s := g s 0 4 8 12 m[0]! m[1]!
  let s := g s 1 5 9 13 m[2]! m[3]!
  let s := g s 2 6 10 14 m[4]! m[5]!
  let s := g s 3 7 11 15 m[6]! m[7]!
  let s := g s 0 5 10 15 m[8]! m[9]!
  let s := g s 1 6 11 12 m[10]! m[11]!
  let s := g s 2 7 8 13 m[12]! m[13]!
  g s 3 4 9 14 m[14]! m[15]!

private def permute (m : Array UInt32) : Array UInt32 := perm.map fun i => m[i]!

/-- The compression function: the sixteen output words. -/
private def compress (cv : Array UInt32) (block : Array UInt32) (counter : UInt64)
    (blockLen flags : UInt32) : Array UInt32 :=
  let s : Array UInt32 := cv ++ #[iv[0]!, iv[1]!, iv[2]!, iv[3]!,
    counter.toUInt32, (counter >>> 32).toUInt32, blockLen, flags]
  let rec go (i : Nat) (s m : Array UInt32) : Array UInt32 :=
    match i with
    | 0 => s
    | i + 1 => go i (roundFn s m) (permute m)
  let s := go 7 s block
  let lo := (List.range 8).toArray.map fun i => s[i]! ^^^ s[i + 8]!
  let hi := (List.range 8).toArray.map fun i => s[i + 8]! ^^^ cv[i]!
  lo ++ hi

/-- Sixteen little-endian words of up to 64 bytes starting at `off`, zero padded. -/
private def blockWords (data : ByteArray) (off len : Nat) : Array UInt32 := Id.run do
  let mut w : Array UInt32 := Array.replicate 16 0
  for i in [0:len] do
    let b : UInt32 := (data.get! (off + i)).toUInt32
    let k := i / 4
    w := w.set! k (w[k]! ||| (b <<< (UInt32.ofNat ((i % 4) * 8))))
  return w

/-- What a node would compress to: enough to derive its chaining value or, for the root,
the output bytes. -/
private structure Output where
  cv : Array UInt32
  block : Array UInt32
  counter : UInt64
  blockLen : UInt32
  flags : UInt32

private def Output.chaining (o : Output) : Array UInt32 :=
  (compress o.cv o.block o.counter o.blockLen o.flags).extract 0 8

private def Output.root (o : Output) : ByteArray := Id.run do
  let w := compress o.cv o.block 0 o.blockLen (o.flags ||| rootFlag)
  let mut out := ByteArray.empty
  for i in [0:8] do
    let x := w[i]!
    out := out.push x.toUInt8
    out := out.push (x >>> 8).toUInt8
    out := out.push (x >>> 16).toUInt8
    out := out.push (x >>> 24).toUInt8
  return out

/-- One chunk (`len` ≤ 1024 bytes at `off`): the output of its last block. -/
private def chunkOutput (data : ByteArray) (off len : Nat) (counter : UInt64) : Output := Id.run do
  let blocks := if len == 0 then 1 else (len + 63) / 64
  let mut cv := iv
  for j in [0:blocks - 1] do
    let flags := if j == 0 then chunkStart else 0
    cv := (compress cv (blockWords data (off + 64 * j) 64) counter 64 flags).extract 0 8
  let j := blocks - 1
  let blen := len - 64 * j
  let flags := (if j == 0 then chunkStart else 0) ||| chunkEnd
  return { cv, block := blockWords data (off + 64 * j) blen, counter, blockLen := blen.toUInt32, flags }

private def parentOutput (left right : Array UInt32) : Output :=
  { cv := iv, block := left ++ right, counter := 0, blockLen := 64, flags := parentFlag }

private def hexChars : Array Char := "0123456789abcdef".toList.toArray

/-- BLAKE3 digest of `data` (32 bytes). -/
def hash (data : ByteArray) : ByteArray := Id.run do
  let n := data.size
  let chunks := if n == 0 then 1 else (n + 1023) / 1024
  let mut stack : Array (Array UInt32) := #[]
  for i in [0:chunks - 1] do
    let o := chunkOutput data (i * 1024) 1024 i.toUInt64
    let mut cv := o.chaining
    let mut total := i + 1
    while total % 2 == 0 do
      let left := stack.back!
      stack := stack.pop
      cv := (parentOutput left cv).chaining
      total := total / 2
    stack := stack.push cv
  let last := chunks - 1
  let mut out := chunkOutput data (last * 1024) (n - last * 1024) last.toUInt64
  while !stack.isEmpty do
    let left := stack.back!
    stack := stack.pop
    out := parentOutput left out.chaining
  return out.root

def toHex (bytes : ByteArray) : String := Id.run do
  let mut s := ""
  for b in bytes.toList do
    s := s.push hexChars[(b >>> 4).toNat]!
    s := s.push hexChars[(b &&& 15).toNat]!
  return s

def hex (data : ByteArray) : String := toHex (hash data)

end Aincrad.Content.Blake3
