import Lean
import Aincrad.Audit.Sha256

/-!
Statement fingerprint.

The digest covers the theorem's elaborated type and the transitive definition
closure of that type: every constant reachable through `getUsedConstants` from the
type, following definition and opaque values, inductive constructors, and the types
of reachable theorems, but not the proofs of theorems (a proof may change freely,
a statement may not). Axioms are left out here and judged by the axiom audit.

Constants from the pinned toolchain (`Init`, `Std`, `Lean`) contribute their name
and type and are not descended into: the toolchain is pinned by `lean-toolchain`
and a changed core statement still changes the digest through its type.

Expressions are serialised structurally; binder names and metadata are ignored so a
renamed bound variable does not move the digest. Entries are sorted by constant
name, so the digest does not depend on traversal order.
-/

open Lean

namespace Aincrad.Audit

partial def serLevel : Level → String
  | .zero => "0"
  | .succ l => s!"(s {serLevel l})"
  | .max a b => s!"(m {serLevel a} {serLevel b})"
  | .imax a b => s!"(i {serLevel a} {serLevel b})"
  | .param n => s!"(p {n})"
  | .mvar _ => "(?)"

private def serBinder : BinderInfo → String
  | .default => "d"
  | .implicit => "i"
  | .strictImplicit => "s"
  | .instImplicit => "c"

partial def serExpr : Expr → String
  | .bvar i => s!"#{i}"
  | .fvar _ => "(fvar)"
  | .mvar _ => "(mvar)"
  | .sort l => s!"(S {serLevel l})"
  | .const n ls => s!"(C {n} [{String.intercalate "," (ls.map serLevel)}])"
  | .app f a => s!"(A {serExpr f} {serExpr a})"
  | .lam _ t b bi => s!"(L{serBinder bi} {serExpr t} {serExpr b})"
  | .forallE _ t b bi => s!"(P{serBinder bi} {serExpr t} {serExpr b})"
  | .letE _ t v b _ => s!"(E {serExpr t} {serExpr v} {serExpr b})"
  | .lit (.natVal n) => s!"(N {n})"
  | .lit (.strVal s) => s!"(T {s.quote})"
  | .mdata _ e => serExpr e
  | .proj s i e => s!"(J {s} {i} {serExpr e})"

private def isToolchain (env : Environment) (n : Name) : Bool :=
  match env.getModuleIdxFor? n with
  | some idx =>
    let root := (env.header.moduleNames[idx.toNat]!).getRoot
    root == `Init || root == `Std || root == `Lean
  | none => false

/-- The serialised entry of one constant and the constants it makes reachable.
`none` for an axiom, which is not part of the fingerprint. -/
private def entry (env : Environment) (n : Name) (ci : ConstantInfo) :
    Option (String × Array Name) :=
  let ty := ci.type
  let head (kind : String) := s!"{kind} {n} : {serExpr ty}"
  if isToolchain env n then
    match ci with
    | .axiomInfo _ => none
    | _ => some (head "toolchain", #[])
  else
    match ci with
    | .axiomInfo _ => none
    | .defnInfo d => some (s!"{head "def"} := {serExpr d.value}", ty.getUsedConstants ++ d.value.getUsedConstants)
    | .opaqueInfo d => some (s!"{head "opaque"} := {serExpr d.value}", ty.getUsedConstants ++ d.value.getUsedConstants)
    | .thmInfo _ => some (head "theorem", ty.getUsedConstants)
    | .quotInfo _ => some (head "quot", ty.getUsedConstants)
    | .ctorInfo _ => some (head "ctor", ty.getUsedConstants)
    | .recInfo _ => some (head "rec", ty.getUsedConstants)
    | .inductInfo i =>
      some (s!"{head "inductive"} ctors {i.ctors}", ty.getUsedConstants ++ i.ctors.toArray)

structure Fingerprint where
  digest : String
  closureSize : Nat
  type : Expr

/-- Fingerprint of the registered theorem `thm`, or `none` if it is not in `env`. -/
def fingerprint (env : Environment) (thm : Name) : Option Fingerprint := do
  let ci ← env.find? thm
  let mut visited : NameSet := {}
  let mut todo : Array Name := #[thm]
  let mut entries : Array (String × String) := #[]
  while todo.size > 0 do
    let n := todo.back!
    todo := todo.pop
    if visited.contains n then continue
    visited := visited.insert n
    let some c := env.find? n | continue
    let some (text, next) := entry env n c | continue
    entries := entries.push (n.toString, text)
    todo := todo ++ next
  let sorted := entries.qsort (fun a b => a.1 < b.1)
  let body := String.intercalate "\n" (sorted.toList.map (·.2))
  return { digest := Sha256.hexOfString body, closureSize := sorted.size, type := ci.type }

end Aincrad.Audit
