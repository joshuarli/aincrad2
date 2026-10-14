# Matrix producer /4 adversarial review

This fresh review covers `86ad4dcc` only, independently cherry-picked as
`f60c3687` onto `2ddd85ad` in the review worktree. Approval is withheld for the
two reproduced defects below. The owner fixes implementation; this review
changes no native or adapter source and gives no R8 qualification.

## Blocking findings

### MP-01 — P1: a full reply channel discards protocol failure

`matrix_boundary.rs:374` breaks when `outputs.try_send(line)` fails. With its
capacity of one, an expected reply can already occupy the channel when the
reader consumes an unsolicited second reply or detects malformed partial EOF.
The second result is discarded and the reader exits. After the owner consumes
the first reply, `finish` sees a disconnected, empty channel at line 405 and
returns success. The closed channel has lost the evidence of protocol failure.

The deterministic probes delay consumption until the reader has finished; they
use worker completion rather than a sleep. Both `expected\nunsolicited\n` and
`expected\nunterminated` return `Ok(())` from `finish`. A third probe sends a
nominal validation request, independently parses a valid bound validation
record with the production wire parser, and obtains the same false success
when an extra line follows it. This is completion failure in the actual peer
supervisor; it is not merely a string-parser discrepancy. The tests deliberately
assert rejection and therefore fail at the reviewed commit.

Fix direction: preserve reader failure and channel overflow as a completion
error, or drain without losing the extra result. A successful child exit and
empty channel must not erase an already observed protocol fault. Keep both the
valid extra-record and malformed partial-EOF regressions.

### MP-02 — P2: the request size check follows unbounded allocation

`matrix_boundary.rs:241` captures the entire request through
`FileSnapshot::capture` and `runner::read_regular_file`; the latter calls
`read_to_end` on an unbounded file. The 64 KiB check at line 242 runs only after
reading and hashing all bytes. A caller-selected oversized ordinary file can
therefore allocate according to its complete size despite the published bound.

The actual owner-lane CLI was invoked under `strace` with a 2 MiB sparse request
file and its actual canonical compile-time root. It read exactly 2,097,152 bytes
from that request and only then returned exit 2 with `boundary request exceeds
64 KiB`. The negative probe expects at most 65,537 bytes to be consumed and
fails. No release inspection, production pair or oracle execution was reached.

Fix direction: reject oversized metadata before allocating, and also impose a
bounded read so concurrent file growth cannot evade the limit. Preserve regular
file, no-symlink, identity and drift checks for admitted requests.

## Reproduction and positive controls

Scratch is under the worktree's ignored `.work/tmp`. `peer-probe.rs` contains
the exact reviewed `Peer` and `parse_answer` definitions, copied from lines
326–502, and imports the actual `wire.rs`, `wire2.rs` and `profiles.rs`.
Its unused pure-operation registry is explicitly stubbed; no production domain
driver or complete matrix evaluator is replaced and claimed as executed.

From `/home/josh/d/aincrad2/.work/wt/review-matrix-producer`:

```sh
PATH=/home/josh/.cargo/bin:/home/josh/.local/bin:$PATH \
TMPDIR=/home/josh/d/aincrad2/.work/wt/review-matrix-producer/.work/tmp \
kache rustc --edition=2024 --test .work/tmp/peer-probe.rs \
  -A dead_code -C link-arg=-fuse-ld=mold -o .work/tmp/peer-probe
.work/tmp/peer-probe --nocapture
```

The original six-probe run has two passing controls and four intentional red
assertions: ordinary clean peer completion and nonzero-exit rejection pass;
extra-record, partial-EOF, valid-final-validation-plus-extra, and request-bound
checks fail. The `strace` evidence is `.work/tmp/request-read.strace`.

Two additional positive checks directly drive the existing actual CLI at
`/home/josh/d/aincrad2/.work/wt/matrix-producer/verification/adapter/target/verif/a2-verification`:
synthetic-counter init and validation both reply while stdin remains open and
then complete cleanly; CRLF produces a protocol error and remains nonpassing
at exit. These passed with:

```sh
.work/tmp/peer-probe actual_cli_harness --nocapture
```

These are harness IPC checks, not native boundary conformance, R8 row credit,
independent model validation or nominated-build parity. Compilation uses only
the standard library and already authored wire modules; no Cargo/native rebuild
or new dependency was needed.

## Source-reviewed protections and limits

All eight changed files were inspected, including CLI dispatch and streaming,
typed reader and writer, ordinary peer execution, A42 migration and changed
tests. Related wire parsers, driver records, nominal case decoding and A42
request/child supervision were read. The working contract, VISION, ROADMAP,
campaign charter and R7/R8 requirements guided the review.

The ordinary producer requires selected adapter bytes to equal its running
driver and uses the canonical compile-time source root. Identity binds the
selected file digest and compiled linked engine; release inspection checks
engine compatibility. It retains separate adapter/oracle state chains,
validates initialization and every nominal transition, checks reply identity,
precondition, input and consumed random prefix, and rejects Unsupported and
IntegrityFailure even when matched. Transition refusal must leave canonical
state unchanged and emit no events. These conclusions are source inspection;
the full actual production-pair path has not run in this review.

`CompletedBoundary` has private fields and is constructed only after actual
peer completion and final checks. Supplied observations produce unexecuted-file
subjects; A42's real server path alone uses the actual-server writer. Generic
reports explicitly inspect release compatibility without claiming consumed
release packs. Authored content is recorded separately. Old `/3` pair reports
and unsupported native/artifact fault producers reject. Every serialized
qualification is developmental-unqualified; matrix admission cannot promote it
to a nominated-build pass, including an externally fabricated report. Parsing
and digests are not authentication.

Current-tree source and content snapshots check bytes plus file identity and
mtime/ctime, and final traversal detects remaining additions or removals.
Replacement and reverted writes to captured files can fail even when final
bytes match. These checks assume trusted parents and do not prove that a
binary was compiled from those exact current source bytes. They do not establish
full component/source attestation, detect every transient directory entry
created and removed between traversals, or confine an adversarial concurrent
parent-directory replacement. Snapshot checks and report publication are
separate filesystem operations. Source/content drift branches were inspected,
not independently exercised by this review.

The streamed request reader bounds each line read to 1 MiB plus its small
framing allowance, rejects missing LF/CRLF through the strict parser, flushes
each answer, and preserves nonpassing exit status after protocol error. MP-01
concerns the peer-side reply channel, not this request scanner.

Child ownership uses bounded channels, pipe workers, deadlines and process
groups on Linux/macOS. Successful finalization stops the owned group, reaps the
direct child and joins workers. Deliberately detached descendants are explicitly
excluded by the README. On a worker timeout `join_workers` takes the handles
and then drops them rather than joining; an excluded descendant holding a pipe
can therefore leave a detached reader until that pipe closes. Cleanup errors
are ignored in `Drop` to preserve the execution error. No universal no-orphan
or every-return worker-join guarantee is established by this review.

## A42 descendant test ambiguity

The previously observed A42 11/12 run and passing exact rerun do not close its
descendant test. Its helper uses only `kill -0`, which cannot distinguish a
live descendant from a zombie. A focused independent probe starts a wrapper
with a same-group `sleep` descendant, finalizes through the exact new peer
cleanup, then reads `/proc/<pid>/status`. It completed with joined pipe workers,
`kill -0` returning true and `State: Z (zombie)`. Thus this assertion can fail
after the process has been killed and its pipes have closed.

```sh
.work/tmp/peer-probe group_descendant_state_diagnoses_kill_zero_ambiguity \
  --exact --nocapture
```

That probe passed. It does not rerun the A42 producer test or prove its complete
cleanup; a state-aware assertion and independent focused recheck remain needed.
No PostgreSQL server was started.

## Decision

`86ad4dcc` is not approved until MP-01 and MP-02 are independently rechecked on
the owner correction. No actual production adapter/oracle pair, nomination,
release parity, PostgreSQL drill, full component/native build, full matrix,
performance gate or full CI ran. All R8 rows retain their existing unqualified
status; current nomination remains none.

## Independent correction recheck

Owner correction `adcdd72c37f1c218deb135a69172340a8000616d` was independently
cherry-picked as `95021e03` after this worktree's original review commit. The
original red results above remain historical evidence. The correction closes
MP-01 and MP-02 within this review scope.

The peer workers now return owned `Result` values. Reader failure, a full reply
channel and writer failure survive until the owner joins the workers. The join
collects both worker results instead of returning before observing a completed
second worker. With the exact corrected `Peer` and `parse_answer` definitions
refreshed in the scratch probe, all three original MP-01 negative tests pass:
extra-record and valid-final-validation-plus-extra return the output-queue error;
partial EOF returns the unterminated-record error. None returns clean completion.

The unchanged actual CLI request probe now observes zero request bytes read
from the same 2 MiB fixture before the size error. The new request reader checks
named metadata before opening, checks the opened descriptor identity and size,
and independently limits reads to 65,537 bytes. It validates final descriptor
and named-file identity and length. A request snapshot retains its bounded
capture mode for subsequent verification, so growth at revalidation cannot use
the generic unbounded reader.

The refreshed main probe passes 11/11 checks with the original compilation
and execution commands above. Besides the three old MP-01 negatives and the
unchanged MP-02 CLI probe, this includes ordinary completion, nonzero exit,
actual CLI init/validate flushing and CRLF rejection, group-descendant state,
reply timeout and blocked stdin write. The two new timeout checks terminate and
reap the child, close input and join both pipe workers; the blocked-write worker
error is retained. These remain harness checks, not production-pair conformance.

`request-cap-probe.rs` separately contains the exact corrected `FileSnapshot`,
request-reader definitions and real regular-file/path helpers, with only the
already cached BLAKE3 library linked. Its two checks pass: capture and verify
accept exactly 64 KiB, growth to 64 KiB plus one fails during verification,
oversized metadata rejects, and symlinks remain rejected. Commands:

```sh
bash .work/tmp/compile-request-cap.sh
.work/tmp/request-cap-probe --nocapture
```

The concurrent-growth race between metadata and read was inspected, not forced
by a scheduled filesystem race: the descriptor's `take(MAX_REQUEST_BYTES + 1)`
keeps that read bounded independently of metadata. The README now explicitly
states that trusted pair definitions, trace/source/content trees and selected
executables are captured in full without an aggregate byte cap, under trusted
unreplaced parents. It also correctly distinguishes captured current-tree
stability from compilation provenance. No aggregate cap or build-source
attestation is claimed.

The A42 test-only process check now reads Linux `/proc/<pid>/status` and regards
zombie/dead state as terminated. It preserves rejection of running descendants
and panics on unexpected process-state read errors. The actual cached corrected
test was independently selected by exact name under `strace`:

```sh
TMPDIR=/home/josh/d/aincrad2/.work/wt/review-matrix-producer/.work/tmp \
strace -f -e trace=execve,kill,wait4,waitid -o .work/tmp/a42-cleanup.strace \
  /home/josh/d/aincrad2/.work/wt/matrix-producer/verification/adapter/target/verif/build/a2-verification/5fd1516a7ce2ea2c/out/a2_verification-5fd1516a7ce2ea2c \
  --exact matrix_server::tests::a_writer_wrapper_cannot_leave_a_descendant_holding_output_open \
  --nocapture
```

It passes 1/1. The trace confirms that `sleep 600` actually started, the owned
group received SIGKILL and the descendant died. The later test guard's direct
PID kill returned ESRCH; it did not rescue a living descendant. The test's
existing assertion requires completion before owner fallback, and the captured
trace supports that meaningful path. This independently closes the original
kill-zero ambiguity for the focused corrected harness test; it does not grant
PostgreSQL durability or universal descendant-reaping credit.

The corrected producer (`86ad4dcc` plus `adcdd72c`) is approved within the
developmental implementation-review scope stated above. No new blocking finding
remains from this recheck. Deliberately detached descendants remain the explicit
supervision exception; a timeout on their held pipe still fails closed without
guaranteeing a worker join. The retained report is unauthenticated developmental
evidence. No production adapter/oracle pair, nomination, release parity,
PostgreSQL, native rebuild, full matrix, performance gate or full CI was run.

## A42 invocation-ownership consumer review

This independent continuation reviews exact consumer commit `7a106775`, its
entire `matrix_server.rs` diff and callers against the approved current
`child_group.rs` helper. Main and `matrix_server_cli` guard forwarding are
coordinator staging outside that consumer commit. The earlier producer approval
does not approve this later consumer or the incomplete coordinated integration.

### MP-03 — P2: an observed lost member wait is not terminal immediately

`matrix_server.rs::child_exited` at lines 1294–1302 maps `Child::try_wait` failure
directly to a rendered `A42Error::Protocol`, leaving the child in `self.child`
and leaving the invocation guard active. Its callers propagate that error and
subsequently call cleanup, which polls the same child again. In contrast,
`terminate` correctly transfers its own wait failures to
`retain_unwaitable_member`. The first ownership-loss observation must use that
same terminal, observe-only transfer before presenting the error; later cleanup
must not recover numeric member authority by retrying the observation.

A new focused probe uses the exact reviewed `child_exited` method and actual
approved helper. It creates a reserved group and one test-owned member, privately
reaps only that exact member with bounded `waitpid(WNOHANG)`, then calls the
method. The actual result is `Protocol("No child process")`, with local child
retained and guard active. The transfer-and-fence assertion fails. This is a
controlled ownership-loss test on a child created by the probe, not a change
to host signal policy or a foreign host reaper. The probe itself transfers the
already reaped handle observe-only before cleanup and starts no PostgreSQL.

```sh
PATH=/home/josh/.cargo/bin:/home/josh/.local/bin:$PATH \
TMPDIR=/home/josh/d/aincrad2/.work/wt/review-matrix-producer/.work/tmp \
kache rustc --edition=2024 --test .work/tmp/a42-wait-ownership-probe.rs \
  -A dead_code -C link-arg=-fuse-ld=mold -o .work/tmp/a42-wait-ownership-probe
.work/tmp/a42-wait-ownership-probe \
  --exact lost_member_wait_must_transfer_before_presenting_error --nocapture
```

The ordinary companion `ordinary_observed_member_keeps_invocation_active`
passes: an ordinarily collected successful child does not fence the invocation.
The probe's small local struct contains only the fields used by this exact
method; it does not execute the complete A42 producer or impersonate its result.
Fix direction: take the failed child and retain it observe-only through the
invocation guard before mapping the wait error. Preserve the original action
and diagnostic, and keep the ownership-loss regression.

### Other consumer checks and limits

The consumer owns its reserved group, member and output readers before exposing
them. Member-spawn failure consumes the anchor reservation. Missing-pipe and
first/second reader setup failures run cleanup; when the second reader cannot
start, the first handle and output receiver are installed in the owning process
before cleanup. Pending joins transfer the actual reader handle into the outer
invocation and fence its next phase. Primary protocol/scenario errors are kept
when cleanup also fails. A successfully consumed group retains its outcome,
so repeated termination and Drop do not recreate numeric group-signal authority.

The actual cached author artifact was independently selected for the new
pending-reader control:

```sh
TMPDIR=/home/josh/d/aincrad2/.work/wt/review-matrix-producer/.work/tmp \
  /home/josh/d/aincrad2/.work/wt/server-group-ownership/verification/adapter/target/verif/build/a2-verification/620e64e25ded2ef9/out/a2_verification-620e64e25ded2ef9 \
  --exact matrix_server::tests::pending_reader_is_retained_and_blocks_the_next_child_phase \
  --nocapture
```

It passes 1/1. Source inspection also finds explicit active checks before
starting children, before final subject inspection, before staging the report
and immediately before publication. Private test wrappers drop their guard
before mutable invocation shutdown and combine primary/shutdown errors.

The coordinator's staged Main wrapper uses the real production reaping probe,
routes configuration failure through owner shutdown, appends cleanup to an
existing primary error, and dispatches hidden modes only with their exact sole
argument. This is a caller source check, not actual normal-CLI execution or an
approval of staged integration. Main and request forwarding were not edited
by this review.

Approval of `7a106775` is withheld pending MP-03 correction and recheck.
The author's reported 15/15 module checks were not repeated as a suite. No old
unsafe pipeline, full native build, normal CLI production execution, PostgreSQL,
actual fencing claim, nomination or parity ran in this continuation. Resources
deliberately detached outside the group remain the stated supervision exception.

### MP-03 correction recheck

Exact A42 correction `9abd3dc8` is independently approved over `7a106775`
within this source-consumer and private-process review scope. The original
ownership-loss reproducer now passes with the actual corrected `child_exited`
and `handle_child_exit_observation` methods and the current approved helper.
Its controlled ECHILD observation returns the original protocol diagnostic with
local child retained=false and guard active=false. The handler takes and
transfers the child observe-only before formatting `A42Error`. Later local
cleanup cannot poll or numerically kill that transferred handle. The unchanged
ordinary-member control also passes. Both were selected by exact name with the
same scratch compile command recorded above.

The recheck also inspects the corrected cleanup fence against the helper's
`record_cleanup_failure` operation. `terminate` records observed cleanup failure
in the outer invocation and caches its original action/reason; repeated calls
return that cached failure. `join_readers` records a fully observed reader panic
even when no pending worker handle remains. The helper keeps the failure sticky
through shutdown, so completed resource cleanup cannot restore qualification
or permit a new phase.

A new standard-library-only scratch probe copies the complete corrected
`SupervisedChild` implementation and its wait/join/reader helpers, plus the
actual A42 error definitions, and imports the current approved group helper.
It drives an ordinary test-owned child to successful completion, joins a
test-owned panicking reader, verifies the guard is fenced, then introduces a
termination-reader panic. Repeated termination preserves the exact first
cleanup result, and outer shutdown retains both observed failure contexts.
This focused test passes 1/1:

```sh
PATH=/home/josh/.cargo/bin:/home/josh/.local/bin:$PATH \
TMPDIR=/home/josh/d/aincrad2/.work/wt/review-matrix-producer/.work/tmp \
kache rustc --edition=2024 --test .work/tmp/a42-cleanup-correction-probe.rs \
  -A dead_code -C link-arg=-fuse-ld=mold -o .work/tmp/a42-cleanup-correction-probe
.work/tmp/a42-cleanup-correction-probe \
  --exact actual_cleanup_joined_panic_stays_fenced_and_cached --nocapture
```

The panic diagnostics in this passing test are deliberate private worker
failures. The probe uses test-owned shell anchors and the helper's test reaping
guard; it does not stand in for normal CLI hidden-mode dispatch or real policy
preflight. The author's direct adapter artifact links older native/presentation
externs and was not treated as an actual CLI or current native execution subject.
No adapter source, Main, helper or caller file was edited by this review.

MP-03 is closed; no further blocking finding remains for `7a106775` plus
`9abd3dc8` in this bounded consumer scope. Whole-producer approval still awaits
the coordinator's final guard integration and actual normal-CLI checks. This
approval gives no actual PostgreSQL fencing, nominated-build, parity, native
semantic, release or R8 qualification. No PostgreSQL or native build ran.
