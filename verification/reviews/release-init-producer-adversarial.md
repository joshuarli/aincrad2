# Retained release-init producer: independent adversarial review

Decision: overall producer approval remains withheld for the first-signal identity
gap below. The terminal repeated-signaling correction is independently approved
at `14a66fdf`; that narrow approval does not close the first-signal gap. The initial
whole-producer approval remains withdrawn. This review does not establish an
actual Native/oracle execution result or qualify any R8 row.

## Subject and scope

Reviewed source commit `32edacf537141ecf918fd2ac12fb49211eda53d2`, the
cherry-pick of `bb4f2ae78a52c96155912771ea8ae8e549909e22`, on `58665236`.
Read the complete seven-file change (1,001 additions, 28 deletions), its ordinary
trace and A42 callers, strict matrix reader and immutable writer, production
release inspection, both release Init adapters, the A39 pair definition and
canonical request source. Reviewed against the public release-init boundary
design, verification README, campaign independence/evidence/R8 boundaries,
AGENTS, VISION and ROADMAP. Also reviewed author correction
`14a66fdf298841aa8b2a3a0d51d480789ece7714`, staged here as `1430cdcb`, including
both changed files, the cleanup state machine and ordinary/release-init callers.
Filesystem, lifecycle, error, API and invariant-type skill checks informed the
review. The reviewer authored only this report and ignored scratch probes; no
production source, theorem, profile, format, register or dependency fix was authored.

## Findings and checked guards

### Closed P2 subset: completed Peer retained process-group signaling authority

`Peer::finish` terminates its owned process group, reaps the child and joins both
pipe workers, but leaves `process_group: u32` armed. `Drop` always calls `abort`,
which signals that same numeric group again. The successfully finished identity
Peer remains in scope across both fixture executions and their verification, so
this can happen much later than its reap. Unix can reuse a reaped PID/process-group
number during that interval; the later cleanup can kill a different group that the
producer never owned. This is inherited from ordinary Peer supervision and is
also exercised by the new release-init lifecycle.

An independent controlled witness confirmed the repeated authority. In the exact
extracted Peer harness, the first peer finished successfully, with its child
reaped and both worker handles consumed. A new blocked shell was started in a new
owned process group. Rebinding only the completed scratch Peer's retained numeric
group to this surrogate modeled identifier reuse. Dropping the completed peer
killed the surrogate with SIGKILL (exit signal 9). The probe targeted only the
child it created; it neither forced global PID reuse nor changed host settings.

The required terminal correction is now present in `14a66fdf` and independently
approved. `PeerCleanup` separates owned group authority, consumed signaling with
a retained outcome, and completed cleanup with a retained outcome. The authority
is consumed before attempting a signal, including a failed attempt. Repeated
`abort` and `Drop` return the cached outcome without signaling again. A separately
unreaped child remains eligible for bounded cleanup without regaining numeric
group authority. Nonzero exit, timeout and worker-error paths preserve failure
and perform terminal cleanup. No further defect was found in this narrow fix.

Five targeted `matrix_peer_lifecycle` tests passed in the owner artifact whose
SHA-256 was independently checked as
`d28f5ebe9cd44d2930b420caac1ad7504ac4e8df237f5ba1c1b1d917429c9d6c`.
Its path is the existing owner unit-artifact path recorded below; this artifact
replaces the earlier bytes at that path. The reviewed `matrix_boundary.rs`
byte-matches the owner source. This remains a focused owner-artifact check, not
an independently built full producer or an actual Native/oracle pair.

A fresh independent scratch harness extracted the exact corrected Peer and
`append_cleanup`, omitting only the unused wire-specific `ask` method. It was
compiled through kache without Cargo or a Native build. Six groups of controlled
probes passed: normal identity finish; nonzero finish preserving exit 7; timeout
finish with child reap; cached worker failure; repeated explicit abort; and a
consumed group signal followed by later cleanup of the separately pending child.
Each terminal state retained no numeric group authority, repeated abort preserved
the cleanup result, and dropping it left a new controlled surrogate responsive.
The original surrogate-kill witness therefore no longer reproduces in terminal
cleanup.

### Open P2 boundary: first numeric group signal follows direct-child reap

The terminal fix retains a separate pre-existing identity gap. `Peer::finish`
calls `Child::try_wait`, then performs its first group cleanup through the numeric
identifier. In the initially reviewed source these are lines 674 and 678; the
corrected source performs reap at line 685 and calls `abort` at line 692.
The group signal launches `/bin/kill`, introducing further syscall and scheduling
boundaries. Terminal disarming does not reserve the identifier across this gap.

Rust documents that successful Unix `try_wait` reaps the child. [Rust Child
documentation](https://doc.rust-lang.org/std/process/struct.Child.html#method.try_wait).
POSIX forbids reusing PID/PGID values while their process/group lifetime continues;
the group lifetime ends when its final member leaves. Remaining group members
therefore preserve the group identity, while an empty group after reap has no
such guarantee. [POSIX process-ID reuse](https://pubs.opengroup.org/onlinepubs/9799919799/basedefs/V1_chap04.html#tag_04_17),
[POSIX process/group lifetimes](https://pubs.opengroup.org/onlinepubs/9799919799/basedefs/V1_chap03.html#tag_03_283).
Linux likewise conditions its unrecycled-child-PID guarantee on the zombie not
having been reaped, and negative-PID signaling selects the group holding that
number at signaling time. [Linux pidfd_open](https://man7.org/linux/man-pages/man2/pidfd_open.2.html),
[Linux kill](https://man7.org/linux/man-pages/man2/kill.2.html).

The possible wrong-group first signal is an inference from these guarantees and
the source order, not an observed actual-host PID-reuse event. Its frequency was
not measured; a short source gap does not bound scheduler delay. No actual host
identifier reuse was forced, unrelated process targeted, or identity-anchor,
pidfd, unsafe or host-setting change attempted. README explicitly acknowledges
this residual boundary. Overall producer ownership approval remains withheld
until a separately authorized identity-preservation correction is implemented and
independently reviewed; approval of the terminal fix does not approve an anchor
design or imply that this remaining boundary is closed.

### Other checked guards

- The `/5` capability combines `captured-release-init`, adapter-linked subjects,
  `inspected-init-fixtures` and `release-init` sources. The strict reader rejects
  `/3`, `/4`, unknown fields, duplicate keys and incompatible capability roles.
  A42 verification uses the same schema constant as every writer. The ordinary
  trace branch keeps its nonempty steps, usable Applied initialization, validation
  chain and full nominal completion guards.
- Only A39 is executable through this seam. Its authored definition binds the
  two actual IDs, equal profiles, exact two LF-terminated canonical wire-v2 Init
  requests and sole `/params/release` contrast. Native and oracle expectations
  are checked independently before full comparable-record equality. Matching
  Unsupported/IntegrityFailure, unexpected case acceptance, a refused control,
  wrong kind/ID/profile/domain/input/precondition, effects and invalid result/post
  shapes cannot create completion. The control must provide valid release pins;
  those pins are checked against its actual inspected directory.
- Both peers and the identity child receive the explicit evidence root and lose
  `A2_CARDINAL`. The selected adapter bytes must equal the executing driver, and
  the embedded engine identity is checked separately. Wrong inherited roots have
  no authority. Substituted selected roots or references require matching request,
  source and retained-fixture bindings. Current-source capture establishes byte
  stability, not compilation provenance.
- Capture preserves malformed manifests, missing payloads and undeclared regular
  files without requiring malformed-input inspection or normalization. Its sorted
  census includes root and file identity, exact byte digests, role limits, an
  aggregate limit including undeclared files and manifest, and at most 64 entries.
  Descriptor reads use limit-plus-one bounds before accepting growth. Root/payload
  links, nested directories, special files and non-UTF-8 entries are unsupported.
  Persistent additions, deletion, replacement and byte drift invalidate completion
  and re-admission. Trusted private parents and immutable inputs remain premises;
  write-and-restore between peer reads is not defeated.
- One shared Init deadline covers identity, launches, four answers and successful
  exits. Capacity-one pipe queues retain unsolicited-output and read failures.
  Explicit failure cleanup retains the primary failure, kills process groups,
  reaps children and observes workers; repeated terminal ownership is corrected,
  while first-signal identity remains open as recorded above. Completion has private fields and is built
  after successful peer lifetimes and fixture rechecks; the writer rechecks inputs
  again before immutable publication. Failed attempts cannot reach that writer.
- External report JSON is unauthenticated evidence. Every admitted capability is
  `DevelopmentalUnqualified`, and matrix qualification returns unsupported before
  developmental results can qualify a nominated build. Runtime admission stays
  off. A39 regular extra-file coverage does not cover the entire A39 scenario;
  A40 retained-handle/archive/relocation behavior is outside this capability.

## Independent bounded checks

The existing owner unit artifact was reused read-only:
`matrix-producer/verification/adapter/target/verif/build/a2-verification/5fd1516a7ce2ea2c/out/a2_verification-5fd1516a7ce2ea2c`.
Its SHA-256 was independently checked as
`e1280ba9499de766a604c4d552b795d5bd6126233b7938394f21b0403243f491`.
The reviewed `matrix_boundary.rs`, `matrix.rs`, `matrix_runner.rs` and
`matrix_server.rs` byte-match the frozen owner source. The independent invocation
`matrix:: --nocapture` passed 53/53, including the release-init rejection controls
and ordinary trace guards. This is a source-family control: the artifact predates
the final test-only scratch-directory creation line and is not exact frozen-commit
compilation evidence; unrelated main/check/mutation inputs also differ.

Two scratch harnesses under this review worktree's ignored `.work/tmp` exercised
the reviewed mechanisms independently. Both used the kache rustc wrapper; neither
ran Cargo or rebuilt a production/Native executable. The process harness extracted
the unchanged Peer supervisor except its unused wire-specific `ask` method and
used the production 1 MiB wire bound. Seven protocol probes passed: explicit root/compiler
override removal and two-call EOF; reply followed by nonzero exit; extra reply;
unterminated record with retained cleanup failure; oversized record; stalled reply
with child reap and worker joins; and an exited wrapper whose descendant retained
a pipe. An eighth ownership probe reproduced P2 as described above. Controlled
shell peers are protocol and ownership witnesses only.

The filesystem harness extracted the exact snapshot, census and regular-file
helpers, using the existing owner BLAKE3 library and matching compiler with literal
production role names and limits. It passed unchanged malformed/missing-manifest
capture, addition, deletion, same-byte inode replacement, same-length content
change and root replacement rejection; non-UTF-8, nested directory and root/payload
link rejection; 64-entry acceptance and 65-entry rejection; manifest, both JSON
roles, pack and undeclared-file limit-plus-one rejection; and aggregate rejection
of five individually allowed sparse files before content reads. An exact-capacity
bounded read passed and growth beyond its cap failed snapshot recheck. Concurrent
growth inside a read was source-reviewed, not deterministically injected.

`git diff --check` passed. Source inspection confirmed A39's canonical definition
and two wire requests; the qualification inventory remains `not-run`. Recording
those IDs in that inventory without a status promotion is coordinator-owned.

## Limits and remaining execution check

No actual release-init Native/oracle pair, ignored `matrix_release_init` integration
test, exact integrated build, PostgreSQL drill, proof gate, full profile, workspace
gate, performance measurement, nomination or release execution ran in this lane.
The existing root Native executable supports the older `/4` producer and is not
evidence that it ran this new Init path. The coordinator must freeze and build the
integrated source after the remaining first-signal identity gap is closed and independently reviewed,
then supply reviewed retained fixtures through
`A2_RELEASE_INIT_REQUEST`, and run the actual-peer test before claiming executable
pair evidence. This rejected review supplies independent implementation findings;
controlled peers and source-family tests do not substitute for that run.

## Independent reservation-design review

Subject: the complete 148-line proposal
`verification/reviews/peer-group-reservation-design.md` at `76056398`.
Decision: the narrow same-driver anchor concept is viable, but design approval is
withheld for the reaping-policy requirement below. No implementation approval is
given. The terminal fix remains approved only in its recorded scope.

The intended topology addresses the first-signal issue: the group identifier is
the anchor PID, while the actual member has a different PID that callers may
reap. A genuinely unreaped anchor, including a zombie, continues to reserve its
PID. Same-session `CommandExt::process_group` joins the member before exec; local
Rust source performs the `setpgid` operation and propagates launch failure. A
failed join must remain a launch failure. The proposed private raw identity,
checked signed conversion, consume-before-signal transition, cached cleanup
outcome and explicit successful cleanup before publication are appropriate.
[Linux setpgid](https://man7.org/linux/man-pages/man2/setpgid.2.html).

### Required before implementation: establish the parent reaping policy

The proposal's statement that unexpected anchor exit leaves a zombie does not
follow merely from avoiding `try_wait`, `wait` and a reap thread. If the parent
has explicitly ignored SIGCHLD or installed SA_NOCLDWAIT, Linux automatically
reaps terminated children; an ordinary retained Rust `Child` does not then reserve
the PID. Linux preserves an ignored SIGCHLD disposition across exec, so this can
be inherited even though the adapter contains no SIGCHLD-setting code.
[Linux wait](https://man7.org/linux/man-pages/man2/wait.2.html),
[Linux execve](https://man7.org/linux/man-pages/man2/execve.2.html).

Revise the design to state the supported parent reaping policy, prohibit another
reaper or later policy change during reservation, and specify how unsupported
auto-reap state is rejected before any numeric group signal. The Linux
unrecycled-child guarantee explicitly requires SIGCHLD not to be explicitly
ignored, no SA_NOCLDWAIT, and no other reaper. The macOS premise must likewise be
supported explicitly rather than inferred from a Linux-only observation.
[Linux pidfd_open retention conditions](https://man7.org/linux/man-pages/man2/pidfd_open.2.html).
No new signal API, unsafe operation, dependency or particular enforcement design
is authorized by this review. An explicit unsupported-invocation contract needs
coordinator acceptance; it cannot be silently added as a proof premise.

### Required lifecycle and ownership clarifications

The temporary signal helper is also an owned child. If its bounded termination
or reap fails, its handle must remain represented as pending cleanup with the
failure retained, alongside any pending anchor or member. Do not drop that
ownership silently, call an unbounded wait, restore group authority or launch a
replacement helper/group. Clarify this in the cleanup stages and resource envelope.
The stated five-child matrix maximum relies on one helper at a time and no next
phase after incomplete cleanup; keep those conditions explicit.

Complete the caller inventory: the existing workflow drill owner in
`workflow.rs` and A42 child session in `matrix_server.rs` also signal a previously
reaped child's numeric group. The proposed Peer/workflow_cli/reproduce adoption
alone does not repair them. Separate coordinator-sequenced owners are appropriate;
each must remain labelled unrepaired until its actual caller uses the reservation.
This does not enlarge the helper's interface into a general supervisor.

The same-driver internal mode, exact shared argument, cleared environment, null
output, bounded stdin reads and no engine/wire operation fit the stated scope.
The retained standard-library pipe must not be inherited by actual members or
signal helpers. Local Linux Rust pipe creation uses atomic O_CLOEXEC; the macOS
fallback sets close-on-exec after pipe creation, so the implementation review must
also examine concurrent spawn ordering and the planned descriptor-inheritance
control rather than infer an atomic cross-platform guarantee. No raw-FD escape
or unrestricted command text is needed by the design.

Read-only verification covered the proposal, relevant local Rust process/pipe
source, official POSIX/Linux lifetime and launch documentation, and the actual
five consumer families. No code, Native build, host signal disposition, PID-reuse
setting, process or executable probe was changed or run for this design review.
All proposed implementation regressions and the eventual actual-peer run remain
required; no performance or memory measurement is claimed.

### Reaping-policy preflight concept assessment

The proposed minimal preflight is accepted as a way to establish the missing
auto-reap exclusion under an explicit closed-driver invariant. Spawn one fresh
same-driver child through a fixed internal immediate-exit mode, before normal
argument/engine initialization. The actual parent must successfully observe and
reap exactly exit zero with bounded `try_wait` before constructing any reserved
group. POSIX generates no terminated-child status when the parent explicitly
ignores SIGCHLD or has SA_NOCLDWAIT; successful collection of that probe's exit
status therefore excludes those conditions for its exit. With no later signal
policy mutation and no foreign reaper, the exclusion continues to hold for the
anchors. [POSIX process status information](https://pubs.opengroup.org/onlinepubs/9799919799/functions/V2_chap02.html).

Source inspection confirmed the adapter's `unsafe_code = "forbid"` and found no
SIGCHLD/sigaction/foreign wait-all path in its current source. These facts support
the stated process invariant; the lint alone is not a proof about every linked
dependency. Anchor handles must remain private, ordinary waiters must target only
their own child handles, and no participating path may change the policy or reap
an anchor before consuming signaling authority. No concrete counterexample was
identified that satisfies all those premises. The reasoning uses the actual
parent's status collection, not a child's signal disposition or `/proc` sampling,
and needs no signal mutation, unsafe code or new dependency.

`None`, timeout, ECHILD, any other wait error and nonzero exit cannot pass this
guard. In an uncertain-policy failure path, do not signal a numeric group or call
`Child::kill` on the probe. Retain its owned pending-cleanup state, observe it only
within bounded reap budgets, report any unresolved cleanup and stop configuration.
A discarded pending child, a timeout converted into success, or continuation into
group launch would invalidate this assessment. The immediate-exit probe is not
permission for an unbounded wait. Successful preflight finishes before anchors
start, so it does not increase the proposal's five-child active matrix maximum.

This approves only the proposed guard concept and its stated invariants. The
exact reservation design still needs its reaping-policy, helper-ownership and
caller-inventory revisions; implementation needs independent normal/auto-reap
rejection and timeout/error-path controls on supported platforms. No guard or
anchor implementation, process probe, signal-policy change, build or broad
producer approval was performed or claimed in this assessment.

### Revised reservation API design decision

Subject: the complete 279-line reservation proposal at `d51de5df`.
Decision: approved as a safe private helper implementation contract with the
mandatory caller-ownership and resource conditions below. This supersedes the
earlier design rejection for the missing reaping-policy premise. It does not
approve an implementation, repair any caller, or close overall producer review.

The revision incorporates actual parent policy collection before reservation,
observe-only uncertain-policy failure, the explicit no-later-policy-change and
no-foreign-reaper invariant, both exact internal same-driver modes, private
guard/reservation fields, borrowed guard lifetime and owned pending errors. It
also includes all five caller families and the macOS non-atomic descriptor setup
ordering requirement. The core `ReapingGuard` to `ReservedChildGroup<'g>` to
consumed cleanup/error sequence has a satisfiable lifetime: create the guard in
the invocation's outer scope, borrow it for groups and their pending failures,
and finish presentation/cleanup while that guard still exists. No raw group
identity, caller-asserted successful policy or unguarded launch is needed.

#### Mandatory integration condition: retain owners through actual error flows

The existing caller interfaces cannot be preserved unchanged on pending cleanup.
`matrix_boundary::run`/`run_release_init` and `reproduce::run_commands` return
plain-string errors. `workflow_cli` command capture and `workflow` drill capture
reduce cleanup errors to strings or report rows; reproduction and full-workflow
loops normally continue after a failed item. `A42Error::Cleanup` likewise stores
only string context, and its request wrapper currently returns that error type.
These shapes do not retain a `GroupFailure<'g>` or an actual-member pending owner.

Each integration must establish an owning invocation failure path that reaches
its real CLI presentation/shutdown scope. A typed group failure and its pending
anchor/helper children, plus the corresponding actual-member owner, must be moved
there while the verified guard is alive; configuration failures retain their
probe there too. Rendering may borrow diagnostics, but `map_err(to_string)`,
formatting into A42Error/report fields, and then dropping the owning failure are
not acceptable. Pure validation helpers may retain ordinary string errors because
they own no child. Existing report schemas need no ownership fields or change.

Pending cleanup is a terminal invocation failure, not an ordinary item failure
that the current workflow/reproduction loops may log and continue past. Preserve
already observed diagnostics, perform bounded permitted cleanup, retain unresolved
owners through nonzero shutdown, and start no later command or phase. All caller
owners must address the actual early-return paths, including failed second-peer
launch, failed member spawn and failed worker setup. A bounded Drop fallback
does not substitute for this explicit owning path. This is a necessary scoped
API/error-flow change justified by live children, not a general supervisor or
permission to add a speculative framework.

#### Mandatory resource condition: enforce one outstanding signal helper

The five-child successful matrix bound is coherent only when no second signal
helper is launched while the first remains pending. The launch mutex alone does
not ensure this: after an adapter termination leaves a pending helper, subsequent
oracle abort or Drop can acquire an unlocked mutex and launch another one. The
shared invocation/guard integration must prevent that transition across groups,
including error unwinding and fallback Drop. It must also prevent a replacement
group or next phase until cleanup is resolved.

If the pending-helper state prevents a later group signal, retain that later
group's owned cleanup and report bounded unsupported/incomplete termination;
do not silently call it cleaned or restore consumed numeric authority. Existing
owned-child cleanup remains available only under the verified reaping/ownership
premise, with wait-error loss of ownership staying observe-only. A test must leave
one controlled helper pending and show that another group's abort/Drop starts no
replacement helper or next phase. An unresolved probe stops before any anchor and
does not contribute hidden children to the successful five-child bound.

Read-only review covered exact revised design and all five current caller/error
families. No build, implementation, pipeline, host signal change, process launch
or PID-reuse test was run for this API design decision. The previously required
controlled tests, macOS spawn audit and separate implementation review remain
necessary before any consumer is labelled repaired. Overall producer approval
remains withheld until actual reserved-group integration closes its ownership gap.

### Frozen helper implementation review: open Closed-state finding

Subject: complete `child_group.rs` at `8b4fd91a` plus follow-up `9882121c`,
and the full 314-line refined reservation design at `8b4fd91a`. The invocation
resource owner is a justified refinement of the prior error API: unresolved
children and workers move into its private shared state before string/domain-error
presentation, so formatting need not detach them. Actual CLI retention and all
five caller transfers still require separate review.

P2: `InvocationOwner::shutdown(&self)` can return success while a caller still
holds a live reserved group. It marks policy Closed, but `signal_once` checks only
the available helper permit. A later `terminate` or Drop on that existing group
can therefore launch a new numeric signal helper after successful shutdown.
The guard's borrowed owner lifetime prevents outliving the owner, but an immutable
shutdown does not exclude this live-borrow sequence.

An exact isolated module witness configured a real zero-exit shell probe, started
a blocked test anchor, and called shutdown successfully while its reservation
remained live. Guard `ensure_active` then rejected correctly, but group termination
still attempted a nonexistent controlled signal helper and returned its launch
failure. This proves the post-Closed launch without any unrelated process target
or host PID reuse. Require shutdown to exclude live capability consumers and
defensively prohibit new helpers after closure; pending shared-store cleanup must
remain available once consumers are dropped. The producer owner confirmed this
finding and is preparing a mutable-shutdown/lifetime correction plus a Closed fence.
That correction is not reviewed or approved by this entry.

The follow-up fixes the inherited-ignore control's exact module-qualified test
selection and asserts that the inner control actually ran. It also records helper
spawn/nonzero failure before releasing the permit. Pending helper state keeps its
anchor and keepalive handle until the helper is reaped, so the parent cannot retire
the numeric reservation while a scheduled helper may still signal it. Unknown
policy and lost wait ownership use observe-only cleanup; macOS configuration is
explicitly unsupported, not inferred from Linux descriptor tests.

An isolated standard-library test crate copied the exact combined helper and was
compiled through kache, without Cargo or a Native build. All ten ordinary module
tests passed; the owned Bash inherited-ignore control proved execution of its
separately ignored inner test. Three additional independent controls passed:
the Closed-state defect witness; nonzero helper failure with cached terminal
error and no repeat group signal; and a channel-blocked worker retained across a
zero-budget shutdown, then observed and joined on a later shutdown after its
controlled release. The latter retained the worker's actual failure.

Coverage limits: the production same-driver hidden modes and real preflight CLI
path were not run; tests use real controlled probe/anchor children. No reviewed
Peer integration or five-caller/CLI ownership transfer is claimed. Controlled
signal-exit policy rejection, post-shutdown live-group exclusion, pending member
transfer and successful final CLI publication suppression need focused integration
coverage. No PostgreSQL, old live reproduction pipeline, Native, wide gate,
performance check or host-wide signal change ran. Helper and whole-producer
approval remain withheld for P2 and the unreviewed integrations, respectively.

### Helper P2 closure and scoped implementation approval

Subject: exact helper correction and design update at
`42ef66856381b5a9165f65d11c92d7a0d6a081b9`, following `8b4fd91a` and
`9882121c`. Decision: the Closed-state P2 is closed; the helper module is approved
within its Linux, verified-parent, no-foreign-reaper/no-policy-mutation scope.
No other P1/P2 helper finding remains in this reviewed slice. This supersedes the
preceding helper rejection, not the overall producer withholding.

Shutdown now requires `&mut InvocationOwner`. The same owner lifetime is carried
by live guards and reserved groups, so the previous configure/group/shutdown/later
terminate sequence cannot compile. An independent exact old-sequence compile
against the corrected helper failed specifically with E0502 at the shutdown
borrow, with the later group termination retaining the conflicting borrow.
The retained module compiler-negative regression passed too. An explicit defensive
Closed-state check also consumes reservation cleanup without launching a new
helper, and its controlled launch effect remains unconsumed.

An exact corrected helper snapshot was compiled independently through kache under
`forbid(unsafe_code)` in an isolated standard-library test crate. All 12 ordinary
module controls and two independent additional controls passed (14 passed, one
inner test ignored by the outer harness). The inherited-SIGCHLD-ignore outer
control separately proved that its selected ignored inner rejection test ran.
The two added controls verified cached nonzero-helper failure after capabilities
are dropped, and a channel-blocked worker retained across zero-budget mutable
shutdown, then joined with its actual failure after controlled release on a later
shutdown. Pending-store ownership therefore remains accessible after live guard
and group consumers are released.

Production Main hidden-mode dispatch, actual same-driver policy configuration,
Peer transfer/cleanup and all five caller integrations still require their own
review. Raw actual-member handles intentionally remain caller-owned until they
are reaped or transferred to the invocation owner; this helper approval does not
prove those transfers occur on every early return. No Native, PostgreSQL, live
old reproduction pipeline, full gate, host-wide signal change or actual PID reuse
ran. The overall release-init producer remains unapproved until those actual
integrations and final publication suppression are verified.

### Reserved Peer and sticky cleanup API continuation

Subjects: helper additions `72612e59` and test-only effect setter `7e211fae`,
complete Peer consumer change `9cb1b1c3`, and the frozen Main helper/internal-mode
change `04e1a35f`. Decision: those helper additions, reserved Peer integration and
Main helper are approved in their bounded scope; no P1/P2 remains in that slice.
The integrated matrix CLI arms and all five actual caller migrations are not
covered by this approval, and whole-producer approval remains withheld.

`record_cleanup_failure` preserves a fully joined worker's observed failure before
Drop/string presentation, deduplicates it and fences later phases even without
pending handles. The test-only signal setter accepts one controlled launch effect;
it exports no numeric group identity or production constructor. Peer now requires
the verified invocation guard and delegates each numeric group signal to its
private reserved anchor. Member/thread launch failures unwind partial ownership.
The first `try_wait` error in finish transfers its child as observe-only before
any later cleanup; abort likewise distinguishes pending owned children from lost
wait ownership. Pending workers transfer before diagnostics, joined errors enter
the sticky owner, and terminal local cleanup caches the outcome without a group
capability. Group reuse and repeated Drop signaling findings are therefore closed
for this actual Peer consumer.

An earlier WIP question about unfinished workers yielding local success was
withdrawn after reading the full frozen function: the existing timeout loop already
adds a failure before transferring the handle. A dedicated exact-source probe
confirmed `finish` returns Err with a pending worker, and its invocation remains
failed. Thus successful peer completion is not inferred solely from eventual
publication suppression.

The exact helper plus the extracted Peer supervisor (only its unused wire-specific
`ask` method omitted) compiled through kache in an isolated standard-library crate
under `forbid(unsafe_code)`. Thirteen ordinary helper controls and six independent
Peer controls passed: completed identity Drop with responsive owned surrogate;
explicit evidence root/compiler removal and exactly two calls; nonzero exit/extra
output rejection; helper nonzero with cached repeated-abort failure; joined-reader
failure retained by Drop after the primary reply error; and pending-reader local
Err with retained ownership through failed shutdown and later controlled release.
The inherited-ignore outer control again proved its selected ignored inner test
actually executed. Two additional tests of the exact `with_reaping` helper passed:
cleanup failure suppresses a candidate success binding, and primary protocol failure
remains first when shutdown also fails. No actual-parent signal disposition changed.

The Main helper creates the owner outside the callback and invokes mutable shutdown
after borrowed capabilities return. Cleanup failure turns callback success into
failure; a callback failure remains primary. Both fixed internal modes are recognized
before normal parsing/initialization and reject any extra argument. Source review
supports those branches, but no normal CLI binary or production same-driver probe
was run here, and the matrix CLI arms still require the coordinator's final glue.

Deadline findings are scoped precisely. Release Init retains one execution deadline
across the three peer launches, identity, four answers and normal completion of
both actual peers, with remaining budget passed between operations and checked
after completion. The policy preflight and retained-input capture are separate
configuration/preparation work. Cleanup is not one global two-second pair window:
the signal-helper observation and anchor cleanup each receive a separate helper
budget; Peer also has separately bounded member reap and worker-join stages; outer
invocation shutdown uses one shared deadline for its retained-resource pass. These
are bounds on individual stages, not a measured total latency guarantee, and no
two-second total cleanup pass is claimed by this review.

The narrow controls do not establish complete wire Init semantics or actual
Native/oracle agreement. Final CLI publication, retained input/error behavior in
all five consumers, rooted production helper modes, targeted integrated compilation
and actual-peer execution remain coordinator-owned. No Native, PostgreSQL, old
live reproduction workflow, wide gate or performance check ran in this continuation.
