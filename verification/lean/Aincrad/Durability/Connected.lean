import Aincrad.Durability.Protocol

/-!
A connected storage protocol for two realms, two principals, two actors and two
request names. Payload and authority identities, positions and trace lengths are
unbounded natural numbers. This is a finite-index protocol model, not a model of
GameSession execution or PostgreSQL. A terminal application denotes one committed
causal effect; the resolver that produces that effect is outside this abstraction.
-/
namespace Aincrad.Durability.Connected

abbrev Realm := Fin 2
abbrev Principal := Fin 2
abbrev Actor := Fin 2

structure Key where
  realm : Realm
  principal : Principal
  request : Fin 2
  deriving DecidableEq, BEq, ReflBEq, LawfulBEq, Repr

inductive Terminal where
  | applied | rejected | expired | superseded
  deriving DecidableEq, BEq, ReflBEq, LawfulBEq, Repr

inductive Stage where
  | received
  | accepted (order : Nat)
  | terminal (outcome : Terminal) (order : Option Nat)
  deriving DecidableEq, BEq, ReflBEq, LawfulBEq, Repr

structure Request where
  payload : Nat
  actor : Actor
  generation : Nat
  stage : Stage
  deriving DecidableEq, BEq, ReflBEq, LawfulBEq, Repr

structure Grant where
  principal : Principal
  generation : Nat
  active : Bool
  deriving DecidableEq, BEq, ReflBEq, LawfulBEq, Repr

structure Tables where
  requests : Key → Option Request
  grants : Actor → Grant
  nextOrder : Nat
  effects : List Key

def authorized (t : Tables) (p : Principal) (a : Actor) (g : Nat) : Bool :=
  let grant := t.grants a
  grant.active && grant.principal == p && grant.generation == g

def setRequest (t : Tables) (k : Key) (r : Request) : Tables :=
  { t with requests := fun q => if q = k then some r else t.requests q }

/-- Receipts derive their recipient and actor/generation from their scoped request.
Projection recipients derive from the active grant used at emission. There is no
independently writable recipient that can disagree with the causal origin. -/
inductive Origin where
  | receipt (key : Key) (before after : Request)
  | projection (actor : Actor) (grant : Grant)
  deriving DecidableEq, BEq, ReflBEq, LawfulBEq, Repr

def Origin.recipient : Origin → Principal
  | .receipt k .. => k.principal
  | .projection _ g => g.principal

structure Prepared where
  tables : Tables
  emissions : List Origin

inductive Operation where
  | accept (key : Key)
  | finish (key : Key) (outcome : Terminal)
  | control (actor : Actor) (principal : Principal) (active : Bool)
  | project (actor : Actor)
  deriving DecidableEq, BEq, ReflBEq, LawfulBEq, Repr

def pendingOrder : Stage → Option (Option Nat)
  | .received => some none
  | .accepted n => some (some n)
  | .terminal .. => none

def emitReceipt (p : Prepared) (k : Key) (r after : Request) : Prepared :=
  { tables := setRequest p.tables k after
    emissions := p.emissions ++ [.receipt k r after] }

/-- Effect identity is checked against the durable causal ledger, in addition to the
accepted receipt stage. The ledger is semantic session state, not another receipt flag. -/
def finish (p : Prepared) (k : Key) (r : Request) (outcome : Terminal) : Option Prepared := do
  let order ← pendingOrder r.stage
  if outcome = .applied then
    if order = none ∨ authorized p.tables k.principal r.actor r.generation = false ∨ k ∈ p.tables.effects then
      none
    else
      let updated := emitReceipt p k r { r with stage := .terminal .applied order }
      some { updated with tables := { updated.tables with effects := p.tables.effects ++ [k] } }
  else if outcome = .superseded ∧ order = none then none
  else some (emitReceipt p k r { r with stage := .terminal outcome order })

def execute (realm : Realm) (p : Prepared) : Operation → Option Prepared
  | .accept k => do
    if k.realm ≠ realm then none else
      let r ← p.tables.requests k
      if r.stage = .received then
        let updated := emitReceipt p k r { r with stage := .accepted p.tables.nextOrder }
        some { updated with tables := { updated.tables with nextOrder := p.tables.nextOrder + 1 } }
      else none
  | .finish k outcome => do
    if k.realm ≠ realm then none else
      let r ← p.tables.requests k
      finish p k r outcome
  | .control actor principal active =>
      let grant : Grant := ⟨principal, (p.tables.grants actor).generation + 1, active⟩
      let tables := { p.tables with grants := fun a => if a = actor then grant else p.tables.grants a }
      some ⟨tables, if active then p.emissions ++ [.projection actor grant] else p.emissions⟩
  | .project actor =>
      let grant := p.tables.grants actor
      if grant.active then some ⟨p.tables, p.emissions ++ [.projection actor grant]⟩ else none

def prepare (realm : Realm) : Prepared → List Operation → Option Prepared
  | p, [] => some p
  | p, op :: rest => (execute realm p op).bind (fun next => prepare realm next rest)

structure Record where
  position : Nat
  epoch : Nat
  before : Tables
  operations : List Operation
  result : Prepared

structure Store where
  realm : Realm
  epoch : Nat
  position : Nat
  tables : Tables
  journal : List Record

def initial (realm : Realm) : Store :=
  ⟨realm, 1, 0, ⟨fun _ => none, fun _ => ⟨0, 0, false⟩, 1, []⟩, []⟩

inductive Admission where
  | inserted (store : Store)
  | retry (request : Request)
  | refused

/-- Ingress is a separate durable transaction. Retry precedes authority validation,
so a terminal receipt remains retrievable even after its grant is revoked. -/
def receive (s : Store) (k : Key) (payload : Nat) (actor : Actor) (generation : Nat) : Admission :=
  if k.realm ≠ s.realm then .refused else
  match s.tables.requests k with
  | some r => if r.payload = payload then .retry r else .refused
  | none => if authorized s.tables k.principal actor generation then
      .inserted { s with tables := setRequest s.tables k ⟨payload, actor, generation, .received⟩ }
    else .refused

/-- A batch installs its validated request/grant changes, causal ledger and generated
publication origins together. Failed preparation exposes no intermediate changes. -/
def commit (s : Store) (epoch position : Nat) (ops : List Operation) : Option Store := do
  if epoch ≠ s.epoch ∨ position ≠ s.position then none else
    let result ← prepare s.realm ⟨s.tables, []⟩ ops
    let record : Record := ⟨s.position + 1, s.epoch, s.tables, ops, result⟩
    some { s with position := s.position + 1, tables := result.tables, journal := s.journal ++ [record] }

def takeover (s : Store) : Store := { s with epoch := s.epoch + 1 }

structure EventId where
  realm : Realm
  position : Nat
  ordinal : Nat
  deriving DecidableEq, BEq, ReflBEq, LawfulBEq, Repr

structure Event where
  id : EventId
  origin : Origin
  deriving DecidableEq, BEq, ReflBEq, LawfulBEq, Repr

def numbered (realm : Realm) (position : Nat) (origins : List Origin) : List Event :=
  List.ofFn fun i : Fin origins.length => ⟨⟨realm, position, i.val⟩, origins[i]⟩

/-- Outbox history is the committed publication projection, not caller-supplied data. -/
def outbox (s : Store) : List Event :=
  s.journal.flatMap fun r => numbered s.realm r.position r.result.emissions

def publish (s : Store) (principal : Principal) (position ordinal : Nat) : List Event :=
  (outbox s).filter fun e => e.origin.recipient == principal &&
    (position < e.id.position || (position == e.id.position && ordinal < e.id.ordinal))

def RecordValidated (realm : Realm) (r : Record) : Prop :=
  prepare realm ⟨r.before, []⟩ r.operations = some r.result

def JournalValidated (s : Store) : Prop := ∀ r ∈ s.journal, RecordValidated s.realm r

def Contiguous (s : Store) : Prop := s.journal.map (·.position) = List.range' 1 s.position

def CommittedOrigin (s : Store) (e : Event) : Prop :=
  ∃ r ∈ s.journal, RecordValidated s.realm r ∧ e ∈ numbered s.realm r.position r.result.emissions

inductive Reachable : Store → Prop where
  | initial (realm) : Reachable (initial realm)
  | receive (s t k payload actor generation) : Reachable s →
      receive s k payload actor generation = .inserted t → Reachable t
  | commit (s t epoch position ops) : Reachable s →
      commit s epoch position ops = some t → Reachable t
  | takeover (s) : Reachable s → Reachable (takeover s)

/-- Unknown transport outcome remains either the old committed store or the complete
candidate. Storage atomicity, isolation and durable WAL remain explicit assumptions. -/
def AtomicStorage (before candidate actual : Store) (reply : Aincrad.Durability.Reply) : Prop :=
  match reply with
  | .acknowledged => actual = candidate
  | .rolledBack => actual = before
  | .unknown => actual = before ∨ actual = candidate

structure RecoveryImage where
  stored : Store
  checkpoint : Nat
  suffix : List Record
  requiredBuild : Nat
  requiredRelease : Nat
  build : Nat
  release : Nat
  checkpointEffects : List Key
  checkpointIntact : Bool

def Origin.appliedKey (origin : Origin) : Option Key :=
  match origin with
    | .receipt key _ after => match after.stage with
      | .terminal .applied _ => some key
      | .received | .accepted _ | .terminal .rejected _ | .terminal .expired _ | .terminal .superseded _ => none
    | .projection .. => none

def Record.appliedKeys (r : Record) : List Key :=
  r.result.emissions.filterMap Origin.appliedKey

/-- This abstract verifier models structural and subject checks, not byte decoding or
hash correctness. Receipts/outbox are retained storage tables, not reconstructed by
pretending that production checkpoint bytes include those tables. -/
def recover (image : RecoveryImage) : Option Store :=
  if image.build = image.requiredBuild ∧ image.release = image.requiredRelease ∧
      image.checkpointIntact = true ∧ image.checkpoint ≤ image.stored.position ∧
      image.suffix.map (·.position) = List.range' (image.checkpoint + 1) (image.stored.position - image.checkpoint) ∧
      image.checkpointEffects = (image.stored.journal.take image.checkpoint).flatMap Record.appliedKeys ∧
      image.suffix.map (·.result.emissions) = (image.stored.journal.drop image.checkpoint).map (·.result.emissions) ∧
      image.stored.tables.effects = image.checkpointEffects ++ image.suffix.flatMap Record.appliedKeys then
    some image.stored
  else none

def readProjection (s : Store) (principal : Principal) (e : Event) : Bool :=
  e.id.realm == s.realm && e.origin.recipient == principal &&
    match e.origin with
    | .receipt .. => false
    | .projection actor grant => authorized s.tables principal actor grant.generation

end Aincrad.Durability.Connected
