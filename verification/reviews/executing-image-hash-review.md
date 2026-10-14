# Independent executing-image hash review

Decision: approved within the executing-image identity scope. No P1 or P2 finding
remains for `6b17f2b99d3df77db0ead2dff72a2922a412d54f` and
`167823698ba229ae91a6cab67e0d2c2ebe1285c0`. This is not whole-producer, Native,
R8, nomination, source-compilation attestation or runtime qualification.

Read both complete diffs and the identity, smoke, mutation production/checking and
parity callers. Also inspected retained-baseline validation, selected executable
capture, ordinary retained artifact reading, the existing helper origin accessor
and the complete new replacement test. The review worktree was rebased onto the
reviewed head; both preceding independent review reports remained byte-identical.

On Linux the new private accessor derives `/proc/self/exe` from the existing
`child_group::executing_driver` declaration. It does not resolve that kernel link
into pathname text. Hash reads therefore address the image held by the process,
including when the old pathname has been unlinked and replaced. The executable
metadata check follows only this internally selected kernel link. Admission still
depends on an accessible, trusted kernel proc mount; no caller-selected path,
replacement retry or Linux runtime fallback is introduced. Access/read failures
propagate. The non-Linux compile-time branch retains the previous `current_exe`
lookup; it does not establish the Linux guarantee on other platforms.

The mutation launcher's digest remains distinct from the retained clean adapter,
source subject and mutation inputs. Checks recompute that same launcher identity
without changing baseline retention or strict ordinary-file validation. Identity
and smoke bind to the executing image. Parity's final adapter hash now does too;
its nominated executable/release hashes and retained copies remain independently
checked. None of these changes converts an executable-byte digest into proof of
compilation source, an approved nomination, semantic agreement or qualification.
No report schema or qualification/status rule changed.

Selected ordinary-file captures were not generalized to accept symlinks. Their
component checks, descriptor/name identity checks and retained-baseline readers
are unchanged. The proc-specific metadata following is not applied to nominated
executables or untrusted artifact paths.

Independently ran the new replacement test in an isolated source-extracted harness
compiled through kache with an existing BLAKE3 dependency artifact: **1/1 passed**.
The full new test body and relevant hash/accessor behavior were retained, with a
minimal fixed-path helper stub. The owned copied ELF was spawned, its pathname
unlinked and replaced with different bytes, and the child successfully checked
its executing-image digest and executable metadata against the original bytes.
This is actual focused Linux test execution, not an exact adapter or CLI build.

The test creates its own PID-named directory with collision-refusing `create_dir`
under ignored worktree scratch. Cleanup targets that owned directory and the one
owned child; no host PID reuse, unrelated process or broad deletion is involved.
Its literal exact child-test selector matches the current test name. Cleanup waits
are test-only and do not alter production supervision deadlines.

The parent-reported closing smoke failure and author's adapter test were not
independently rerun. No missing-proc, non-Linux, standalone unlink-without-replacement
or integrated identity/mutation/parity invocation was run here. The parent owns
the exact normal build and closing smoke. No Native build, Cargo suite, PostgreSQL
run, full gate, performance measurement or qualification promotion ran in this
review. `git diff --check` passed. Only this report and ignored review-worktree
scratch were authored.
