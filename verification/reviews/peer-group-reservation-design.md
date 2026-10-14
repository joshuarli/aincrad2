# Verification child-group identity reservation

Status: independently approved design, with the private helper implementation
being reviewed separately from its five callers. No normal CLI rebuild, Native
change or qualification result is claimed. This follows terminal cleanup fix
`14a66fdf`; that fix consumes
repeated signaling authority but does not close the first-signal ownership gap.

## Problem and actual callers

The actual consumers are `matrix_boundary.rs::Peer`,
`workflow_cli.rs::ChildOwner`, `reproduce.rs::ExecutionOwner`,
`workflow.rs::ChildOwner` (the drill owner), and
`matrix_server.rs::SupervisedChild` (the A42 session). They can reap their child with `try_wait` and
later signal its old numeric group. With no remaining live group members, that
identifier may be reused before `/bin/kill` executes. Scheduling delay makes this
an ownership gap, not a safe interval justified by elapsed time.

These five real callers justify one narrow private verification helper for group
identity reservation. Their wire protocols, output workers, command environment,
nominal success criteria and report writers remain owned by their existing
modules. No general task supervisor, lifecycle framework, Native wrapper, new
dependency or unsafe operation is proposed.

## Required parent policy and configuration guard

An unreaped Rust `Child` reserves a PID only when its actual parent does not
auto-reap or allow another reaper to consume its status. Inherited SIGCHLD ignore
or SA_NOCLDWAIT invalidates the original proposal even without an explicit wait.
The supported invocation contract therefore requires normal status collection,
no later signal-policy mutation, and no foreign wait-all or anchor reaper throughout
reservation. The closed driver and linked participating paths must be audited for
those invariants; `unsafe_code = "forbid"` alone does not prove dependency behavior.
No signal reset, signal query, unsafe code or new dependency is authorized.

Before any affected workflow creates an anchor or signals any child, the actual
parent launches one fresh same-driver policy probe through a fixed internal
immediate-exit mode. The probe has cleared environment, null stdin/stdout/stderr,
no group setup, no engine initialization, and no wire or report operation. Its
own helper dispatch occurs before ordinary argument parsing. Bounded parent
`try_wait` must actually collect and reap exactly exit zero. This observed status
excludes auto-reaping for that exit; the explicit no-later-policy-change and
no-foreign-reaper invariants carry that exclusion forward to anchors. This is a
conditional supported-parent guarantee, not universal process identity safety.

`None` cannot grant a guard; timeout, ECHILD, any other wait error, launch failure
or nonzero/signal exit rejects configuration. While policy is unknown, cleanup may
only perform bounded observation with `try_wait`. It must not call `Child::kill`,
launch a signal helper, signal a numeric PID/group, or start another group phase.
No alternative probe, signal-policy repair or retry-to-success is performed.

An unresolved probe remains an owned `Child` in the configuration failure object.
The caller retains that object through presentation and the nonzero CLI shutdown
boundary, attempts only bounded observe-only cleanup, and reports any still-pending
child. It may not erase ownership by converting the error into a plain string or
continue into a workflow. An unresolved child at shutdown is an explicit unsupported
cleanup result, never a successful configuration or an implied completed reap.

This is a once-per-affected-invocation guard, not a global configuration framework.
Pure CLI commands and the internal helper modes need not recursively run a probe.
All five effectful caller entries require the guard before group work; group
construction cannot perform an implicit probe or accept a boolean/string claim.

## Reservation and narrow surface

The implemented resource-retention seam refines the original proposed API below:

```rust
InvocationOwner::new(cleanup_budget: Duration) -> InvocationOwner
owner.configure_reaping(execution_budget: Duration)
    -> Result<ReapingGuard<'owner>, GroupFailure>
owner.ensure_active() -> Result<(), String>
owner.shutdown(&mut self) -> Result<(), String>
guard.spawn_anchor() -> Result<ReservedChildGroup<'owner>, GroupFailure>
guard.ensure_active() -> Result<(), String>
group.spawn_member(&mut Command) -> Result<Child, GroupFailure>
group.terminate(&mut self) -> Result<(), GroupFailure>
failure.diagnostic() -> &str
guard.retain_member(Child, label: &str)
guard.retain_unwaitable_member(Child, label: &str)
guard.retain_result_worker(JoinHandle<Result<(), String>>, label: &str)
guard.retain_unit_worker(JoinHandle<()>, label: &str)
guard.record_cleanup_failure(diagnostic: &str)
```

The invocation owner is an outer, concrete child/pipe-worker owner, not a task
framework. Probe failures and group failures transfer unresolved ownership to its
private shared state before returning diagnostics. Thus the existing String and
A42Error presentations cannot discard pending child or worker handles by formatting
an error. The CLI must retain this owner through final presentation and shutdown;
an explicit shutdown error prevents success and is appended without masking the
primary error. Both capabilities borrow the owner; a guard cannot outlive it.
Fully joined cleanup failures also enter the owner before string/Drop presentation,
even when no pending handle remains. They fence effectful continuation and remain
visible at shutdown; semantic/protocol failures alone do not use that adapter.
Mutable shutdown statically requires all live reservation consumers to be released
first. The exact live-group/shutdown/later-terminate sequence is rejected by the
borrow checker. Shutdown also closes the invocation mechanically, and group cleanup
defensively refuses a new helper in Closed state. Cloneable guards share that same
lifetime and cleanup state.

The signal permit has Available, Running, and Pending states. Pending owns the
actual helper, its still-unreaped anchor, and its private keepalive input. The
anchor must not be reaped until the helper has actually been reaped: a scheduled
but not-yet-executed numeric helper still depends on reservation. Another active
group consumes its authority without launching a replacement helper when the
permit is unavailable; its own member/anchor cleanup remains bounded and failure
is retained. A lost-wait-ownership child is observe-only, including at subsequent
shutdown passes. No error can restore the failed invocation or retry a numeric
group signal.

The initial implementation configures only Linux. macOS fails configuration with
an explicit unsupported descriptor-spawn-order diagnostic until all concurrent
launches through the close-on-exec fallback interval have been audited. Linux
results are not macOS evidence. The real inherited-ignore unit control uses an
owned Bash trap/exec subprocess: this host's BusyBox `/bin/sh` trap/exec did not
preserve that disposition and therefore did not exercise the rejection path.

Proposed module: `verification/adapter/src/child_group.rs`, private to the binary,
with only crate-visible entry points needed by those callers. The exact proposed
surface is:

- `configure_reaping(execution_budget, cleanup_budget) ->
  Result<ReapingGuard, ConfigurationFailure>`: resolves the actual executing driver,
  launches its fixed policy probe, and constructs the guard only after the actual
  parent reaps exit zero. Both budgets are `Duration`. Guard fields are private;
  there is no Default, deserialization, caller-status constructor or raw child
  handle. `ConfigurationFailure` retains the primary diagnostic and a private
  probe state: not launched, observed/reaped, or unresolved child with its latest
  wait failure. It exposes diagnostic access and bounded `observe_cleanup`, never
  a signal or kill operation. Failure ownership cannot become a guard later.
- `ReapingGuard::spawn_anchor(cleanup_budget) ->
  Result<ReservedChildGroup<'_>, GroupFailure<'_>>`: starts the same driver's fixed
  anchor mode and retains its `Child` and piped stdin. The reservation borrows
  the verified guard. There is no standalone or unguarded group constructor,
  command-text input, raw group accessor or alternative production launch path.
- `ReservedChildGroup::spawn_member(&self, command) -> Result<Child, SpawnFailure>`:
  configures the caller's actual `Command` to join
  the still-reserved anchor group using safe `CommandExt::process_group`, then
  spawns it. It refuses a consumed reservation. The caller keeps the actual
  child's handle and its pipe workers. No raw group number is exported. A member
  launch failure retains reservation cleanup ownership until the caller observes
  cleanup, appends its errors and stops; it does not silently drop a live anchor.
- `ReservedChildGroup<'g>::terminate(self) -> Result<(), GroupFailure<'g>>`: consumes
  the reservation and numeric signaling authority once, performs the
  group termination attempt while the anchor is still unreaped, then boundedly
  terminates/reaps that owned anchor and reports the retained outcome. Repeated
  attempts cannot signal again. Pending errors retain only owned-child cleanup,
  not a reusable reservation. Drop is only a bounded fallback; successful callers
  must explicitly observe cleanup before publishing results.
- `run_anchor()` and `run_policy_probe()`: the normal driver's internal helper
  entry points described below. Neither can construct a guard or reservation.

`GroupFailure<'g>` retains primary/cleanup diagnostics and any pending owned cleanup,
not just text. Group errors may not be erased by returning a plain string while
owned children remain. Pending group cleanup borrows the same verified guard and
owns exactly the nonempty pending subset: anchor, signal helper, or both. Actual
member handles remain in the caller's corresponding pending-child owner.
Completed outcomes cache diagnostics without a PID or signaling capability.
Pending errors expose bounded `cleanup_owned_children`, with no group signal or
new-helper launch. A wait error that loses child ownership is observe-only, never
permission to signal a possibly reused PID. Callers retain all pending owners
through failure presentation and shutdown and cannot continue into a next phase.
Observation does not manufacture success. No raw child handle is exported from
configuration or group failures.

Only module tests may inject controlled probe/anchor launch effects. Their status
must still be collected by actual `spawn`/`try_wait`; there is no mock success
guard, signal-policy bypass or test-created semantic producer token.

The anchor's unreaped PID reserves the numeric group identity. The actual peer's
PID differs from the group ID, so reaping that peer cannot release the reservation.
Even unexpected anchor exit retains the PID as an unreaped zombie until the group
termination attempt has consumed signaling authority. No anchor `try_wait`,
`wait`, reap thread or status probe may run before that point. A failed member join
is a launch failure, not permission to switch to an unanchored group.

Use checked conversion of the anchor's PID into the signed group argument. There
is no fallback group, zero-group substitution or caller-selected numeric identity.
Only Linux and macOS process groups are supported, as in the existing producer.

## Internal anchor mode and descriptors

The coordinator owns the exact `main.rs` dispatch. Proposed branch, before normal
argument parsing and operation initialization: recognize exactly one shared
internal argument, `__verification-peer-anchor`, reject extra arguments, and
return `child_group::run_anchor()`. The helper performs only bounded-buffer,
blocking stdin reads until EOF. It emits no wire record, report, identity,
nomination or producer capability and performs no engine or fixture operation.
The second exact shared argument, `__verification-reaping-policy-probe`, likewise
rejects extras and dispatches `run_policy_probe()` before normal argument parsing
or operation initialization. That helper immediately returns exit zero; it does
not configure itself, spawn a child, inspect signal policy or perform an engine
operation. The same driver path and these fixed arguments are selected internally,
not from a manifest or caller-provided program. The coordinator owns these two
branches and the passing of the verified guard into affected workflows.

Production anchors execute the same driver, not `/bin/sh`. Their environment is
cleared, stdin is a standard-library-created pipe retained exclusively by the
owner, and stdout/stderr are null. No shell, recipe or content override is read.
The parent never writes anchor input. Successful `Command::spawn` reports the
configured process-group/exec launch; no additional readiness protocol or worker
thread is required. Unexpected exit cannot authorize early reap.

The retained pipe must remain close-on-exec: use only standard-library piped
handles, never raw-FD conversion or duplication, and do not inherit it into the
actual member. Test this invariant with a controlled member still running after
the parent closes its test anchor-input handle. Production keeps that handle open
until the termination attempt has consumed group authority. Closing it early can
make the anchor exit, but must still never reap the anchor early.

Linux's standard-library pipe creation uses atomic close-on-exec. The macOS
fallback sets it after creating the pipe; do not claim cross-platform atomicity.
Serialize the helper's probe, anchor, member and signal-helper spawns through one
narrow launch mutex, including anchor pipe creation/close-on-exec setup. The
closed-driver contract also prohibits unrelated concurrent spawn during that
non-atomic setup interval. Audit actual caller/thread ordering rather than assume
that the mutex covers code outside this module. If that ordering cannot be
established on macOS, reject/defer its supported configuration rather than add an
unsafe descriptor fix or claim the inheritance control passed.

## Lifecycle and failure windows

Private lifecycle stages first distinguish unknown-policy configuration probe and
verified parent policy; only the latter can create a reserved anchor. Group stages
are reserved anchor, consumed signaling with retained
anchor/outcome, and fully reaped cached cleanup outcome. No stage after signal
consumption carries authority to target a numeric group. Only still-unreaped
owned `Child` handles may receive later individual termination/reap attempts.

1. Policy probe fails or remains pending: retain its explicit configuration error
   owner, use observe-only bounded cleanup, return unsupported configuration and
   start no anchor, member, signal helper or next workflow phase.
2. Anchor launch fails: no member exists, return the launch error. If an anchor
   exists before a later constructor failure, the group failure owns its cleanup.
3. Anchor launch succeeds but member spawn/configuration fails: unwind the reserved
   group, kill/reap the anchor and close its pipe. Keep the member-launch error
   primary and append any cleanup failure. Do not silently retry an unanchored
   member or change the executable.
4. Member runs or exits: its normal owner may poll/reap it. The reservation remains
   untouched, including after unexpected anchor exit. The actual member's exit
   status alone determines nominal peer success; an anchor's planned SIGKILL is
   cleanup, not a semantic peer result.
5. Completion or cancellation: consume group signaling authority; signal once
   while the anchor remains unreaped; then reap the anchor and actual member and
   observe the existing pipe workers. Closing stdin or reporting a worker error
   cannot restore group authority.
6. Group signal fails or its helper times out: retain the failure and consume the
   numeric authority anyway. Bounded individual cleanup may still target owned,
   unreaped anchor/member handles. There is no numeric group retry after reap.
   Pending owned-child cleanup remains distinguishable from fully reaped cleanup.
   A signal helper that cannot be boundedly reaped remains an owned child in the
   pending cleanup state. Do not drop its handle, replace the helper, relaunch a
   group or start a next phase. It is outside the target group and must receive
   its own bounded cleanup only under the verified ownership premise.
7. Reap/worker failure: retain the cleanup error on repeat cleanup. Neither a
   timeout nor a detached descendant permits a completed evidence token or proof
   success. Cleanup errors never replace the primary execution failure.

Termination/reap polling must use bounded `try_wait`, including the temporary
`/bin/kill` helper; no new unbounded `wait` path is introduced. The callers' existing
execution deadlines remain separate from cleanup budgets. Anchor and member
launches charge the remaining execution budget. A pathological host that cannot
terminate/reap an owned child remains a reported cleanup failure, not a success.

## Resource envelope and limits

The extra direct process count is exactly one anchor per active owned group. For
the matrix invocation, its one policy probe finishes and is reaped before any
group begins. Unknown/pending probe failure stops there with at most that one
child. For the pair, identity uses two direct children and finishes before the pair;
the simultaneous adapter/oracle use four direct children. One sequential signal
helper raises the maximum to five controlled children, excluding the producer.
That bound requires one helper at a time and no new phase or replacement group
after pending anchor, member or signal-helper cleanup. Pending children remain
in their typed error owners; they are not invisible additions to this envelope.
Existing pipe workers remain at most four for the two active peers; the anchor
needs none. Each group also adds one retained stdin-pipe write handle and one
child handle. This adds process memory/startup cost; no performance or memory
measurement is claimed, and campaign final gates remain coordinator-owned.

The anchor reserves identity, not a sandbox. A deliberately detached descendant,
hostile external group join, inherited unrelated descriptor, OS resource failure
or privileged external interference is not covered by an ownership guarantee.
Known callers must preserve the verified reaping policy, have no foreign reaper,
not create detached work, and preserve their existing
bounded-output and cancellation contracts. All evidence remains developmental;
no runtime admission or broader platform guarantee is enabled.

## Test-first implementation and ownership

The producer owner owns the helper and `Peer` integration. The coordinator owns
normal CLI helper/guard wiring and sequences disjoint `workflow_cli`, `workflow`,
`reproduce` and `matrix_server` owners. No
caller is described as repaired until it actually uses the reviewed reservation.

Before implementation approval, independently review the typed policy guard,
observe-only unknown-policy failure owner, private pending signal-helper ownership,
closed-driver/no-later-policy-change/no-foreign-reaper premise and macOS spawn ordering,
then the unreaped-anchor premise,
safe process-group join, descriptor policy and every partial-launch/cleanup state.
Then retain controlled regressions for actual zero-exit policy collection, nonzero
and signal exits, wait errors including ECHILD, and timeout/pending probe ownership.
Assert no numeric or direct-child signal in every unknown-policy path and no late
conversion of a failed configuration into a guard. A controlled timeout child must
be released through its test-owned input/event, not killed through the unknown
configuration owner. After a frozen normal CLI build, the coordinator runs the
real inherited-SIGCHLD-ignore rejection with a test-owned shell; no host-wide
signal disposition is changed. Platform checks remain explicit, not inferred from
a Linux result.

Retain controlled regressions for successful and unexpected anchor exit
without early reap; actual-member exit before group termination; retired group
surrogate survival; failed member launch unwinding; nonzero/timeout/worker-error
cleanup; single-attempt signal failure with pending-child cleanup; pending signal
helper retention and no replacement helper/next phase; no descriptor inheritance;
and repeated abort/Drop preserving errors without further signals.
Keep the existing ordinary trace and init-only nominal-completion guards intact.
Actual adapter/oracle runs happen only after independent review and the frozen
normal CLI rebuild. No Native, PostgreSQL, full suite or qualification promotion
is authorized by this design alone.
