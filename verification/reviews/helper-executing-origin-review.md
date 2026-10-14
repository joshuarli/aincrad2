# Independent helper executing-origin review

Decision: approved within the Linux helper-origin scope. No P1 or P2 finding
remains for `8de1000717eb8c5d4a507f3d8f898a8ff20b0594` and documentation precision
fix `6dc0c324975490cf055f6fa29bbd13bd791cde8d`. This is not whole-producer,
Native, R8, nomination or runtime qualification.

Read the complete helper implementation, both production launchers, five new
filesystem controls, existing lifecycle controls and the complete corrected origin
note. The earlier filesystem/lifecycle/API review applies to this narrow follow-up.
The production change introduces one private crate-visible fixed path accessor;
policy probes and anchors both call it directly. Neither resolves the proc link
into old pathname text, accepts a caller-selected origin, retries a replacement
driver, or falls back to another executable. Linux proc documentation explicitly
supports executing the program reached through this link after its pathname is
unlinked. [Linux proc executable link](https://man7.org/linux/man-pages/man5/proc_pid_exe.5.html).

The selected origin is the spawning process's currently executing inode. Returning
the fixed `/proc/self/exe` path does not attest compilation source or nominate an
engine. Linux admission still requires accessible, trusted kernel proc identity
links; missing or inaccessible proc produces the existing explicit launch failure
and terminal invocation error. No unavailable-mount test was run. Non-Linux
configuration remains explicitly refused, and no macOS execution is claimed.
The symlink-follow policy is deliberate and specific to this trusted kernel link.

An independent exact helper snapshot compiled through kache in an isolated
standard-library crate under `forbid(unsafe_code)`. With the actual compiler in
`A2_TEST_RUSTC`, all 18 ordinary controls passed. Both ignored inner controls were
actually exercised by their outer selected-subprocess tests. The five origin cases
passed for probe/anchor after replacement or unlink and anchor after rename.
They execute an owned ELF copy, check its parent kernel device/inode and exact
bytes before and after the pathname change, and call the actual helper launchers.
The replacement has different inode and bytes. The test harness's internal-mode
arguments select an empty test filter and exit zero; these controls do not execute
the production anchor dispatch or establish semantic peer behavior. The fixed
kernel-link mechanism, rather than a separately observed child identity reply,
establishes launch origin. Prior four failing pathname controls are author-recorded
evidence and were not independently rerun here.

Existing real inherited-auto-reap rejection, pending helper/anchor reservation,
descriptor isolation, sticky cleanup failure, retained worker and mutable shutdown
controls also passed. The actual rustc E0502 control ran and passed; it was not
inferred from the source signature. No dependency, unsafe code, production format,
wire contract, cleanup deadline or resource-envelope change is introduced.

The corrected note keeps causal attribution honest: the earlier full-gate anchor
ENOENT occurred after the proof/negative phase, but that gate captured neither the
inode transition nor the replacing Cargo invocation. The standalone controls prove
the deleted-path mechanism; they do not attribute that earlier failure to a named
build. Workflow intended-executable byte comparison is separately owned and remains
outside this approval.

`git diff --check` passed. No Native build, normal CLI rebuild, PostgreSQL run,
full gate, host mount/signal change, performance measurement, actual release-init
pair or qualification promotion ran in this review. Only this report and ignored
review-worktree scratch were authored.
