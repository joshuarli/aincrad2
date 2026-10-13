import Lean
import Aincrad.Audit.Sha256
import Aincrad.Audit.Fingerprint
import Aincrad.Audit.Registry

/-!
The axiom and statement audit.

Imports the modules named by a registry, and for each registered theorem requires
that it exists in its module, is a theorem, depends (transitively) on exactly
`propext`, `Classical.choice` and `Quot.sound` and nothing else, and has the
recorded statement fingerprint. Every refusal prints one line

    REJECT <code> <theorem> <detail>

and the process exits 1; a clean run prints the theorem count and exits 0.
-/

open Lean

namespace Aincrad.Audit

def allowedAxioms : List Name := [`propext, `Classical.choice, `Quot.sound]

/-- Axioms that mean "trust the compiler's evaluation": the kernel-facing axioms and
the per-proof axiom `native_decide` introduces (its name contains a `_native`
component). -/
def isNativeEvaluation (a : Name) : Bool :=
  a == `Lean.ofReduceBool || a == `Lean.ofReduceNat || a.components.contains `_native

private def runCore (env : Environment) (x : CoreM α) : IO α := do
  let (a, _) ← x.toIO { fileName := "<audit>", fileMap := default } { env }
  return a

private def classify (thm : Name) (ci : ConstantInfo) (axioms : Array Name) :
    Array String := Id.run do
  let body : Option Expr := match ci with
    | .thmInfo t => some t.value
    | _ => none
  let direct (a : Name) : String :=
    if body.any (·.getUsedConstants.contains a) then "direct" else "transitive"
  let mut out := #[]
  for a in axioms do
    if a == `sorryAx then
      out := out.push s!"REJECT sorry {thm} via={direct a}"
    else if isNativeEvaluation a then
      out := out.push s!"REJECT ofReduceBool {thm} axiom={a} via={direct a}"
    else if !allowedAxioms.contains a then
      out := out.push s!"REJECT axiom {thm} axiom={a} via={direct a}"
  return out

private structure Options where
  registry : String := "../contracts/registry"
  print : Bool := false
  /-- When set, every registered module must be in the import closure of this module, so
  that one `leanchecker --fresh` of it replays every registered theorem. -/
  closureOf : Option Name := none

private partial def parseArgs (opts : Options) : List String → Except String Options
  | [] => pure opts
  | "--registry" :: p :: rest => parseArgs { opts with registry := p } rest
  | "--closure-of" :: m :: rest => parseArgs { opts with closureOf := some m.toName } rest
  | "--print" :: rest => parseArgs { opts with print := true } rest
  | a :: _ => throw s!"unknown argument {a}"

unsafe def audit (opts : Options) : IO UInt32 := do
  unless Sha256.selfTest do
    IO.println "REJECT internal sha256 self-test failed"
    return 1
  let text ← try IO.FS.readFile opts.registry catch e =>
    IO.println s!"REJECT bad-registry {opts.registry} {e}"
    return 1
  let entries ← match parseRegistry text with
    | .ok es => pure es
    | .error msg =>
      IO.println s!"REJECT bad-registry {opts.registry} {msg}"
      return 1
  let modules := entries.foldl (fun (acc : Array Name) e =>
    if acc.contains e.module then acc else acc.push e.module) #[]
  initSearchPath (← findSysroot)
  -- Extensions (notation, unexpanders) are loaded only to pretty-print a statement for a
  -- human; the accepting audit never runs initializers of the modules it judges.
  if opts.print then enableInitializersExecution
  let env ← try
      importModules (modules.map fun m => { module := m }) {}
    catch e =>
      IO.println s!"REJECT missing-module {modules} {e}"
      return 1
  let mut rejects : Array String := #[]
  if let some root := opts.closureOf then
    let rootEnv ← try importModules #[{ module := root }] {}
      catch e =>
        IO.println s!"REJECT missing-module #[{root}] {e}"
        return 1
    let closure := rootEnv.header.moduleNames
    for m in modules do
      unless closure.contains m do
        rejects := rejects.push s!"REJECT module-not-replayed {m} not-imported-by={root}"
  for e in entries do
    let some ci := env.find? e.theorem_ | do
      rejects := rejects.push s!"REJECT missing-theorem {e.theorem_} module={e.module}"
      continue
    unless ci matches .thmInfo _ do
      rejects := rejects.push s!"REJECT not-a-theorem {e.theorem_}"
      continue
    let home := env.getModuleIdxFor? e.theorem_ |>.map (env.header.moduleNames[·.toNat]!)
    if home != some e.module then
      rejects := rejects.push s!"REJECT wrong-module {e.theorem_} declared-in={home} registered-in={e.module}"
      continue
    let axioms ← runCore env (collectAxioms e.theorem_)
    let bad := classify e.theorem_ ci axioms
    rejects := rejects ++ bad
    let some fp := fingerprint env e.theorem_ | continue
    if opts.print then
      let ty ← runCore env <| (Meta.MetaM.run' (do
        withOptions (fun o => (o.setBool `pp.fullNames true).setBool `pp.rawOnError true) do
          let f ← Meta.ppExpr fp.type
          return toString f))
      IO.println s!"{e.module} {e.theorem_} {fp.digest}"
      IO.println s!"  type: {ty}"
      IO.println s!"  closure: {fp.closureSize} constants, axioms: {axioms.toList}"
    else if fp.digest != e.fingerprint then
      rejects := rejects.push
        s!"REJECT statement-changed {e.theorem_} recorded={e.fingerprint} actual={fp.digest}"
  for r in rejects do IO.println r
  if rejects.isEmpty then
    IO.println s!"audit: {entries.size} registered theorems in {modules.size} modules; \
      axioms outside {allowedAxioms}: 0"
    return 0
  else
    IO.println s!"audit: FAILED {rejects.size} rejections over {entries.size} registered theorems"
    return 1

end Aincrad.Audit

unsafe def main (args : List String) : IO UInt32 := do
  match Aincrad.Audit.parseArgs {} args with
  | .error msg =>
    IO.eprintln s!"audit: {msg}\nusage: audit [--registry FILE] [--print]"
    return 2
  | .ok opts => Aincrad.Audit.audit opts
