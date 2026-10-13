import Aincrad.Oracle.Wire
import Aincrad.Oracle.Wire2

/-!
The Lean oracle: JSON Lines requests on stdin, one response or error record per
input record on stdout, exit 0 when every record was accepted and 2 otherwise.
-/

open Aincrad.Oracle

partial def loop (stdin stdout : IO.FS.Stream) (lineNo : Nat) (bad : Bool) : IO Bool := do
  let raw ← stdin.getLine
  if raw.isEmpty then return bad
  let line := if raw.endsWith "\n" then (raw.dropEnd 1).toString else raw
  let n := lineNo + 1
  let answer : Except ErrorCode String :=
    if announcesV2 line then (answerV2 line).map Record.encode
    else (parseRequest line).map encodeResponse
  match answer with
  | .ok out =>
    stdout.putStrLn out
    stdout.flush
    loop stdin stdout n bad
  | .error code =>
    stdout.putStrLn (encodeError code n)
    stdout.flush
    loop stdin stdout n true

def main : IO UInt32 := do
  let bad ← loop (← IO.getStdin) (← IO.getStdout) 0 false
  return if bad then 2 else 0
