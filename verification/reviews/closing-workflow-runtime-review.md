# Closing workflow runtime source review

This independent review approves the two bounded fixes at root commits
`720d62fa` and `a48e12ea` within the source/configuration scope below. No P1 or
P2 defect was found in their intended Linux, trusted-repository and local Docker
configuration. This is not approval of the pending closing runtime rerun or a
qualification result.

## Executing-image admission

`workflow_cli.rs::exhaustive_prerequisite_error` previously required pathname
equality with the standard adapter. The correction instead opens the Linux
executing inode through the approved helper's `/proc/self/exe` entry point and
compares its full bytes with the standard adapter file. Different file lengths,
different bytes, read errors and trailing bytes reject. Fixed-size buffers keep
comparison memory bounded. Atomic replacement of the standard pathname with
the same executable bytes is accepted without pretending the inodes are equal.

The standard adapter must be a regular non-symlink file. Its canonical path
must remain inside the canonical repository root, and final named/opened
device/inode checks plus path re-resolution reject a replaced pathname during
comparison. The selected oracle must still resolve to the standard oracle.
Both exhaustive consumers run this prerequisite before dispatch; rejection
retains explicit NotRun rows rather than executing another image silently.

The Linux kernel proc mount and its identity links must be trusted and
available. An unavailable executing link rejects; there is no pathname fallback.
Non-Linux exhaustive admission explicitly reports its unsupported requirement.
This review does not claim Windows support or audited macOS supervision.
Final inode/path checks do not confine adversarial concurrent parent changes or
detect every in-place write after comparison. The repository and executable
files must remain trusted and immutable through dispatch. Byte identity is not
source provenance, nomination, full feature/build metadata or parity evidence.

## PostgreSQL launch configuration

`workflow.rs::Postgres18` now probes `pg_isready` with `-h 127.0.0.1`. This
requires the intended TCP listener rather than accepting readiness from the
temporary Unix-socket-only initialization server described by the owner's
runtime diagnosis. The published address remains an ephemeral IPv4-loopback
port; the existing parser rejects other hosts and port zero before constructing
the database URL.

The launch command reads the newly created data directory's Unix UID/GID and
passes them as numeric Docker `--user` values. It also sets
`TMPDIR=/var/lib/postgresql` on that same bind mount. Under the intended
non-root host-owned data-directory configuration, database and entrypoint
scratch writes therefore use the data owner's credentials and remain inside
the disposable mount. Docker mount sources remain explicit command arguments;
non-UTF-8 names and comma-containing mount sources reject. No shell
reinterpretation was added.

The owner separately verified the installed PostgreSQL 18 entrypoint's numeric
user/NSS-wrapper path. This review did not inspect the container or independently
repeat that image check. Root-owned data with entrypoint privilege changes,
UID-remapped/rootless or remote Docker daemons, and other image versions are
not established by these source tests. The data directory and its parents remain
trusted; metadata lookup is not handle-relative confinement.

Existing cleanup still removes the named disposable container and data
directory, preserves errors from both, and makes cleanup failure nonpassing.
The correction does not add an ownership/chmod workaround during cleanup.
The real pre-fix migrate reset and permission-cleanup failures are not closed
by argument inspection alone. Successful final startup, TCP connections,
durability execution and filesystem/container removal require the parent's
actual rerun. Existing Docker subprocess deadline/daemon behavior was outside
this two-fix review; no broader lifecycle audit or assurance is implied.

## Focused verification

The full two-commit diff, prerequisite callers, Docker startup/readiness and
cleanup callers, scratch creation, loopback parsing and the approved executing
driver helper were read. The root's conflict resolution retains the current
reserved-group `drill_with_descendant(&mut group, ...)` path while adding the
PostgreSQL argument controls; this review did not execute an older process
supervision pipeline.

Five independent standard-library probes pass. They contain the exact root
prerequisite/file-comparison functions and Docker command builders, with the
helper's exact executing-driver path entry point. They check byte-identical
atomic replacement, different bytes, symlink rejection, TCP/UID/GID/bind/TMPDIR
arguments, and comma-source rejection. Tests create only private artifacts under
this worktree's ignored `.work/tmp`; they never execute Docker, PostgreSQL, a
native adapter domain or an oracle. Commands:

```sh
PATH=/home/josh/.cargo/bin:/home/josh/.local/bin:$PATH \
TMPDIR=/home/josh/d/aincrad2/.work/wt/review-matrix-producer/.work/tmp \
kache rustc --edition=2024 --test .work/tmp/closing-runtime-probe.rs \
  -A dead_code -C link-arg=-fuse-ld=mold -o .work/tmp/closing-runtime-probe
.work/tmp/closing-runtime-probe --nocapture
```

The result is 5 passed, 0 failed. Parent-reported type-family and argument
controls are separate evidence, not additional runs claimed by this review.
No native build, PostgreSQL/container run, performance gate, full workflow,
nomination, release parity or qualification gate ran. The pending actual closing
rerun owns the runtime decision.
