# Release initialization boundary: proposed execution seam

Status: design only. No implementation, build, executable run, PostgreSQL drill,
nomination, performance result or qualification is claimed. Runtime admission stays
off; all proposed execution evidence is `DevelopmentalUnqualified`.

## Inspected behavior and ownership

The design worktree is based on `2ddd85ad`. The ordinary boundary producer was
read in `.work/wt/matrix-producer` at `86ad4dcc` with its in-progress P1/P2 changes.
That mutable implementation must be integrated and frozen before dependent work.
The deleted release pairs were inspected through commits `23a6830d` and
`bbaedd7f`; restoring those trace definitions would restore their unsupported
execution assumptions.

The existing Rust boundary is `Driver::init`/`ErasedDriver::answer`, not a symbol
called `StatefulDomain`. `ops/release.rs::ReleaseDomain::init` accepts exactly
`{"release":"release/fixture-name","schema":"release.params/1"}`. It joins the
safe relative reference to `A2_EVIDENCE_ROOT`, calls `inspect_directory`, and thus
calls production `a2_release::inspect`. It does not build a recipe or require
Cardinal. Acceptance returns the real inspected state's projection; refusal
returns its loader class and no state. `driver::init_record` preserves a panic as
`IntegrityFailure`, schema unsupported as `Unsupported`, and malformed parameters
as a wire error. None is a defined loader refusal.

`Aincrad/Oracle/Ops/Release.lean::initOp` independently reads the same relative
directory under `A2_EVIDENCE_ROOT` through `snapshotOf` and the Lean reader. Its
accepted projection and refusal token are returned on wire v2. Both peers can
therefore answer one actual `Body::Init` request today without any transition.
Here Native means the Rust production loader called by the separately labelled
adapter-linked executable. It does not mean a nominated Worldlab executable or
`LoadedRelease::into_execution`.

The ordinary `matrix_boundary` producer requires nonempty `trace::Case.steps`,
Applied initialization with nonnull state, validation, and completion of every
nominal transition. Its selected release is only inspected for compatibility;
peer processes currently inherit the evidence-root environment. That selection
does not bind a release-domain request's actual fixture. `release_corpus::run`
materializes recipes and calls Native inspection directly, but reduces results
to strings and uses the older oracle exchange without this producer's deadline
and completion checks. In the inspected trees its case-emission condition is
`o.ok() && o.rust == o.reader`, without an Applied guard: matching refusals may
also be emitted as cases. Neither that condition nor an accepted-only correction
supplies a valid init-only trace capability.

## Smallest change

Add a release-specific init pair entry point alongside ordinary boundary traces.
Keep `trace::Case`, trace parsing, successful-state requirements, wire v2, the
release parameter schema, Native release types and every production format
unchanged. Do not add a generic lifecycle framework or fake transition.

Use the existing `matrix_boundary` peer supervisor and immutable report writer.
Its implementation owner should keep supervision private to the matrix boundary
module and expose one narrow init-pair run entry point to `main.rs`. A separate
private `CompletedReleaseInitPair` capability can only be constructed after both
real peers finish both selected init calls, their exits and workers succeed, and
input rechecks succeed. The existing `CompletedBoundary` continues to represent
complete nonempty traces.

The new CLI operation is `matrix-release-init --file REQUEST --root REPO`.
Its strict request schema `a2-matrix-release-init-request/1` selects the registered
pair definition, adapter executable, oracle executable, absolute retained
evidence root, and a timeout in `1..=60000` milliseconds. It selects no recipe,
compiler, shell command, fallback source tree or caller-supplied observation.

The registered pair uses `a2-r8-paired-release-init-inputs/1` and names a row,
request-source path, actual case/control request IDs, contrast `/params/release`,
and separately authored expected Native and oracle result classes for each
member. The source holds exactly two canonical wire-v2 release Init requests
with the same profile, domain and parameter schema. Only their `params.release`
leaf differs after excluding the request IDs. IDs identify the actual calls;
they are not invented report labels. Expectations must declare the case's named
refusal and the control's Applied acceptance. No expectation is derived from the
reply that it is supposed to check.

This contrast proves selection of different retained fixtures. It does not claim
the artifact bytes differ at one semantic field. A recipe or literal fixture
author must establish the intended malformed/control relationship in its own
focused test and review. No report may call changing only a fixture reference a
proof of a one-field artifact mutation.

## Exact selected inputs

The producer resolves each request's safe relative reference under the explicit
root and captures those two directories before executing. That resolved location
is the selected fixture: there is no independently chosen compatibility release
standing in for it. Set `A2_EVIDENCE_ROOT` explicitly on both peers; never inherit
it as input authority. Apply the same explicit root to the identity child if
needed, without changing its identity protocol. Remove recipe/compiler overrides
from the child environment because initialization consumes retained artifacts.

Do not call `inspect` as a prerequisite for capturing the malformed fixture.
Instead retain a deterministic census of each root and every immediate entry's
name, kind, byte length and exact ordinary-file bytes identity. Missing expected
payloads and undeclared ordinary files must survive capture and reach the real
loader. A malformed manifest need not expose any parseable release ID. The
first seam supports existing ordinary directories with ordinary files only;
root links, payload links, nested directories, special files and non-UTF-8 names
are unsupported capture inputs and never passing executions. This intentionally
leaves their R8 coverage open.

Bound census entries and file reads before allocation, including growth during
the read. Reuse release file-size and aggregate-size limits for known roles;
permit at most 64 immediate entries and charge undeclared files to the aggregate
byte bound. A fixture over these capture bounds is unsupported, not evidence of
the loader's size-limit refusal. Do not follow links or recurse. Read descriptor
metadata and verify named/descriptor identity using the existing boundary file
checks. Include root identity and sorted listing; reread the census and all bytes
after peer completion and immediately before report publication. Re-admission
rechecks the same retained fixtures. Any addition, deletion, replacement or byte
change invalidates completion.

The parent and retained root must be private, trusted, and not published into
during the run. Before/after checks do not defeat adversarial write-and-restore
between peer reads; this is the existing immutable-buffer/trusted-parent premise,
not a strengthened concurrency claim. Do not change Lean `snapshotOf` or Native
loader premises to hide this limit. The producer reads already retained fixture
directories; fixture construction/materialization is separate and finishes
before capture. It never normalizes, repairs, rebinds or rewrites selected input.

The accepted control's inspected release supplies the existing header release ID
and manifest digest, checked against its actual successful Native projection.
Those fields identify only that control. A new typed `ReleaseInit` source variant
binds the request file, pair definition and exact request-source bytes, both
fixture references and census digests, and the execution source closure. Its
report must make that distinction explicit. No malformed fixture identity is
invented from the control's manifest.

## Outcomes, completion and evidence

For each member retain the exact request line sent, both full init reply lines,
and peer completion. Check `kind`, actual `id`, profile, domain, null `pre`, and
exact `input == params`. Init has no events or random draws. Applied requires a
nonnull canonical release projection; Refused requires null `post` and its named
class. Only these two forms are completed initialization outcomes. Yielded,
Ended, Unsupported, IntegrityFailure, wire errors, malformed replies, closed
peers, timeout, nonzero exit, extra replies and cleanup failures are nonpassing.
A refusal is a completed init call, not a completed state trace.

Compare full Native/oracle records using the existing comparable encoding after
binding each peer's implementation label. Also check each independently authored
expected class. Matching IntegrityFailure or Unsupported is never agreement.
Unexpected acceptance of the malformed case fails even if both peers accept;
refusal of the valid control fails even if both peers refuse. Expected differing
Native/oracle classes remain an explicit unsupported parity boundary, not a
successful pair. Failed attempts may retain diagnostic replies and the failure
reason, but cannot create the completed capability or a successful sealed pair.

Use one pair deadline across launch, identity, four init answers and normal peer
completion. Pass remaining time into reused supervision; cleanup has a separate
bounded termination/reap budget. Bound wire input/output with current wire-v2
limits and capacity-one queues. Close stdin, require successful exits and no
additional records, stop owned process groups, observe workers, then publish.
Early returns terminate owned children; cleanup errors are reported without
replacing the primary failure. Do not use `oracle::exchange` for this seam.

Extend the typed matrix header with `CapturedReleaseInit` and
`InspectedInitFixtures`, paired only with `AdapterLinked`, `ReleaseInit` sources
and ordinary Boundary evidence. Retain current actual adapter/oracle/driver byte
bindings and embedded engine identity; the adapter must still be the executing
driver's actual bytes. Do not require malformed-case engine compatibility before
its inspection. The control is an inspected input, not authorized execution.

Increment only the development pair-report schema from `/4` to `/5` and migrate
all in-tree writers, readers and tests together; do not add an old-schema shim.
Add a strict init observation shape (`mode: init`, one request and one reply per
side, completed status) rather than making trace counters optional. Ordinary
captured-trace admission retains its existing guards. The matrix row remains
nonpassing for qualification through the existing developmental guard; local
structural/init validation may succeed but is never a profile pass, closing
subject, nomination, runtime admission or release execution claim.

## Ownership and test-first implementation order

| Owner | Files and responsibilities |
| --- | --- |
| Boundary producer | `verification/adapter/src/matrix_boundary.rs`: private init capture/capability, explicit peer root, bounded fixture census and completion; reuse supervision without weakening trace rules |
| Matrix schema/admission | `verification/adapter/src/matrix.rs`, `matrix_runner.rs`, `main.rs`: strict `/5` header/source variants, dedicated writer and dispatch, retained fixture/request validation and unchanged qualification refusal |
| Fixture owner | New release-init pair definitions and request JSONL under `verification/corpus/paired/` and `verification/corpus/matrix/release-init/`; separately retain concrete directories under the evidence root, select only supported rows and preserve exact recipe/literal inputs |
| Integration tests/docs | `verification/adapter/tests/matrix_boundary_stream.rs` plus a focused release-init test file; `verification/README.md`: init-only command, explicit roots and limitations |
| Independent reviewer | New bounded review of implementation, wrong-root substitution, outcomes, completion and fixture stability; no author self-qualification |

First write a failing filesystem/process test using an accepted control and a
single named malformed regular-file fixture. Require exactly one Init per member
per peer, with no Validate or Transition, explicit evidence roots, and retained
Applied/refusal records. Then test unexpected accepted case, refused control,
matching integrity/unsupported, malformed wire, wrong IDs/domain/input and wrong
post shape. A controlled peer is only a negative protocol witness; it does not
count as real Native/oracle execution evidence.

Before implementation is accepted, run the same focused positive pair with the
actual adapter and actual compiled oracle and assert full records and authored
classes. Test inherited wrong root, swapped references, changed request/source,
fixture addition/deletion/replacement and modification during a controlled
handshake, failed peer exit, oversize/extra reply, stalled input and descendant
pipe ownership. Keep existing ordinary trace guards. Also test that a successful
init pair still produces an unsupported developmental qualification result and
that failed attempts publish no successful sealed pair. Run only named adapter
tests and the new focused real-executable test; no workspace or production build
is justified by this design alone.

## Remaining blockers and scope

The producer owner's P1/P2 changes are uncommitted dependencies. API and report
schema ownership must be coordinated after they freeze; this design grants no
implementation permission and owns only this new review document.

No currently retained malformed/control pair was executed here. The fixture
owner must demonstrate that the specific control is accepted by both real peers
and that the malformed class is independently supported. Reader/runtime drift
and limits that cannot yield a valid control remain findings. A38's existing
zero-size sequence row is not satisfied by unrelated JSON or roster refusals.
A39 currently has no registered case/control IDs in the inspected base; concrete
IDs and intended obligations need registration together before capture counts.

A39 symlink cases need a later explicitly bounded link-preserving observation
policy; rejecting a link during capture is not evidence of Native refusal.
Oversize-file refusals and root absence also remain outside this initial input
scope. A40 retained-byte/archive/relocation behavior needs a real stateful
execution seam that preserves the inspected handle while the original is moved
or changed. An init-only pair does not test that behavior, and mutable recipe
output cannot stand in for an immutable selected artifact. Leave A40 open.

No dependency is proposed. NativeLoadedRelease, production schemas/manifests,
Lean theorem premises and engine behavior stay unchanged. Verification for this
document was read-only inspection and `git diff --check`; executable correctness,
builds, perf gates and implementation checks have not been run.
