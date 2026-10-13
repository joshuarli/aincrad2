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
