# Verification helper executing-inode origin

The actual frozen f354 settlement anchor launch failed with ENOENT after the
proof/negative phase. A separate actual standalone filesystem probe demonstrates
that replacing or unlinking a still-executing inode makes `current_exe()` return
deleted pathname text, whose subsequent `Command` launch fails with ENOENT. Both
helper launchers had that reproducible origin bug. The nested negative Cargo path
can rebuild the driver pathname, and concurrent Cargo work was also active, but
the full gate did not record the actual inode/path transition or identify which
Cargo invocation replaced it. Its ENOENT is consistent with this mechanism, not
an observed attribution to a particular build. Retrying pathname text or launching
a newly built replacement would not preserve the current driver's identity.

The helper now owns one private crate-visible identity access primitive:
`child_group::executing_driver() -> &'static Path`, fixed to `/proc/self/exe`.
Both direct helper spawns use this kernel link without resolving it into pathname
text. Workflow identity comparison can open it and compare actual inode/bytes to
the intended CLI; pathname equality is not executable identity. This is not a
source compilation attestation or nomination API.

Support remains Linux-only under the existing policy admission. It additionally
requires an accessible, trusted kernel proc mount whose identity links remain
unchanged during the invocation. The spawning process's executing inode is the
origin, including when its old filesystem name is unlinked or atomically replaced.
An absent/inaccessible proc link produces the existing explicit launch error and
failed invocation; there is no alternate pathname, platform, or different-driver
fallback. No absent-mount namespace test is claimed on this host.

## Actual regression evidence

The standalone standard-library test harness copies its executing ELF to a unique
owned `.work/tmp` directory and actually executes that copy. An inner selected test
compares the original bytes and device/inode to `/proc/self/exe`. It then either
unlinks the executing path, atomically replaces it with a different copied
`/bin/sh` inode, or renames it while retaining its link. The kernel device/inode
and exact executable bytes are checked again; byte equality is stronger than a
digest equality. The replacement's inode and bytes must differ from the original.

Before the production change, the actual replacement and unlink tests failed:

| Control | Before | After |
|---|---|---|
| policy probe after atomic replacement | ENOENT | completed real exit-zero collection |
| anchor after atomic replacement, guard configured first | ENOENT | launched, member completed, group cleaned |
| policy probe after unlink | ENOENT | completed real exit-zero collection |
| anchor after unlink, guard configured first | ENOENT | launched, member completed, group cleaned |
| rename with live link retained | passed | passed |

These are explicit harness-plumbing controls, not semantic R8 or nomination
evidence. The copied unit binary's fixed helper-mode arguments select an empty
test filter and actually exit zero; the parent still performs real spawn/status
collection. The test never supplies a fabricated wait status or valid guard. The
production driver retains its dedicated internal immediate-exit and pipe-blocking
helper dispatch; no test harness mechanism changes that dispatch.

The focused origin filter is 5/5 green. All standalone helper controls are 18/18
green, with both ignored inner controls actually exercised through their selected
outer subprocess tests. The prior reaping-policy, pending-helper/anchor ownership,
descriptor inheritance, mutable-shutdown E0502, pending-worker, and observed
cleanup-error controls remain unchanged and green. No Native build, actual CLI
gate, workflow behavior change, format change, dependency, unsafe code, or runtime
qualification promotion was run in this lane. The separate workflow caller's
pathname identity comparison remains coordinator-owned follow-up work.
