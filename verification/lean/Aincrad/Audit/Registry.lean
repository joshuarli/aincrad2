import Lean

/-!
The theorem registry: a plain text file, one registered theorem per line,

    <module> <theorem> <statement fingerprint, 64 hex digits>

Blank lines and lines starting with `#` are ignored. The registry is the only thing
the audit trusts to say what must be proved.
-/

open Lean

namespace Aincrad.Audit

structure RegistryEntry where
  module : Name
  theorem_ : Name
  fingerprint : String
  line : Nat

private def isHex64 (s : String) : Bool :=
  s.length == 64 && s.all fun c => c.isDigit || ('a' ≤ c && c ≤ 'f')

/-- Parses registry text; the error names the offending line. -/
def parseRegistry (text : String) : Except String (Array RegistryEntry) := do
  let mut out : Array RegistryEntry := #[]
  let mut seen : NameSet := {}
  let mut lineNo := 0
  for raw in text.splitOn "\n" do
    lineNo := lineNo + 1
    let line := raw.trimAscii.toString
    if line.isEmpty || line.startsWith "#" then continue
    match ((line.split Char.isWhitespace).toList.map (·.toString)).filter (!·.isEmpty) with
    | [m, t, f] =>
      unless isHex64 f do
        throw s!"line {lineNo}: fingerprint must be 64 lower-case hex digits"
      let thm := t.toName
      if seen.contains thm then throw s!"line {lineNo}: theorem {t} registered twice"
      seen := seen.insert thm
      out := out.push { module := m.toName, theorem_ := thm, fingerprint := f, line := lineNo }
    | _ => throw s!"line {lineNo}: expected `<module> <theorem> <fingerprint>`"
  return out

end Aincrad.Audit
