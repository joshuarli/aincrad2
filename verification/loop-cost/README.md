# Verification loop cost

This directory holds a dependency-free runner and the proposed P7 measurement profile. The runner records one
command's wall time and exit status when the host is clear before and after it. The `run` record also reports
whether process-group cleanup had to signal remaining members. It counts apparent bytes and regular files
without following symlinks. It does not clear caches, build the engine, infer a cold cache, measure CPU or
process-tree memory, or claim that command output is correct.

Build `measure.rs` with the active Rust toolchain through `kache`, placing the executable under `.work/tmp`.
Run it from a repository worktree with `.work/tmp` present and ignored. Arguments after `--` are passed directly
to the program; no shell is inserted. Command stdin is closed, stdout and stderr are inherited, and `TMPDIR` is
set to the worktree's `.work/tmp` for that command.

The command starts in its own Unix process group. After the direct child exits, the runner kills any remaining
members of that group and reaps the direct child. The `group_signal` field is `sent` when cleanup had to signal
remaining members; treat that run as an incomplete workload, not a successful speed result. `wall_ns` includes
group cleanup. The runner is not a subreaper: after group members exit, the host init process or configured
subreaper reaps orphaned grandchildren. A command that daemonizes or moves descendants into another process
group is outside this cleanup boundary.

```text
loop-cost run proof-cold cold --cwd verification/lean -- lake build
loop-cost run proof-warm warm -- make verification-check
loop-cost run x13-warm warm -- make verification-check verification-smoke
loop-cost run oracle-start warm --cwd verification/lean -- .lake/build/bin/oracle
loop-cost size verification/corpus
loop-cost size verification/adapter/target/verif/a2-verification
```

The state word is the caller's label; the runner cannot establish cache contents. Use separate, disposable
`.work` targets for cold runs and keep the target directory fixed for warm runs. For the mutation lane, label
the first run in each `mutation-runner-*` checkout `cold`; later runs that reuse its `engine-*/target` are
`warm`; wrap the lane's exact `a2-verification mutation-check` invocation. Do not compare a cold worker with
another worker's warm cache. Capture `rustc --version`, `cargo -V`,
the Kache wrapper/version, profile flags, target triple, and `CARGO_BUILD_JOBS` alongside any run result. The
engine identity records the rustc version, target, and encoded rustc flags, but does not include the wrapper.

Every timed call checks `perf-gate-ready` with no arguments before starting and with `-1` immediately after
command exit and process-group cleanup. A busy pre-check returns 75 without spawning the command; a busy
post-check discards that run's timing. A discarded cold run has warmed its target, so the next cold attempt
needs a different disposable target. Run each command at most three times in one measurement session. The
runner's timing is wall time only. Profile CPU with a separate unreported run, and record peak process-tree
memory with a tree-aware method; neither can be inferred from this wrapper process. `size` is a static census
and does not use the time gate.

## Proposed profile

No timing or binary-size budgets are set here. P7 records these measures from the same source revision, toolchain,
target, profile, features, corpus and workload before choosing any numeric budget:

| Measure | Workload and state | Budget now |
|---|---|---|
| Cold proof build | Full accepted Lean closure, fresh `.lake` output under `.work` | unset |
| Warm affected-module build | One actual changed module, then its affected Lake closure | unset |
| Axiom audit | Registered closure after the proof build is warm | unset |
| Kernel recheck | `leanchecker --fresh Aincrad` with the exact `LEAN_PATH` | unset |
| Oracle start | Oracle process with closed stdin and the built artifact | unset |
| Cases per second | Fixed corpus and mode; include successful, failed, and inconclusive counts | unset |
| Mutation loop | First and subsequent semantic mutations per isolated engine cache; wall time split from copy/sync, build, and detection only if measured separately | unset |
| Peak memory | Peak resident bytes for one lane and for the full configured concurrency | existing cap: 8 GB peak per lane, 4 GB steady |
| Corpus size | Apparent bytes and file count under `verification/corpus` | unset |
| Tool binary size | Built `a2-verification` bytes | unset |

At the closing-v4 subject `1412cf48`, `verification/corpus` contains 231 regular files totaling 1,863,528
apparent bytes, with no symlinks. `verification/lean/.lake/build/lib/lean` contains 124 `.olean` files
(127,885,864 bytes) and 124 `.ilean` files (5,959,114 bytes). The oracle executable is 9,866,560 bytes and the
`a2-verification` adapter CLI is 36,565,376 bytes. Both executables include debug information and are
unstripped; these are build artifact sizes, not release-size figures. No tool binary-size budget is set.
Aggregate process-tree resident memory remains unmeasured: no attributable per-lane high-water value is
available, so the existing 8 GB peak and 4 GB steady caps are unverified. The reported eight-minute mutant loop
has no qualified baseline from this lane; treat that duration as an unverified report.

Two campaign limits already constrain the proposal: a command over ten minutes is an egregious loop defect, and
a measured regression over 1.25 times its baseline is a defect. X13 permits the warm `verification-check` plus
smoke subset to join `make ci` at P8 only when their combined warm cost is below 300 seconds. These are existing
stop lines; the remaining budgets stay unset until P7 measurements pass the seven-question benchmark review.

## Mutation build mechanism to measure

Each mutation runner checkout has a persistent engine copy and its own `engine-*/target`; `tree_name` includes
the source checkout path. Four runner checkouts therefore start four independent Cargo caches. The runner
synchronizes unchanged files without changing their timestamps, then patches and builds the adapter in that
checkout. A first mutation in each checkout can pay a separate cold build.

`a2-verification` directly links the engine crates. A change in `a2-base` invalidates itself and every linked
dependent in the verified Cargo graph: content, protocol, battle, battle-text, story, model, agent, simulation,
cardinal, runtime, release, server and the adapter. Separately, the release build script watches and hashes all eight
causal crate trees to derive `A2_SEMANTICS_SOURCE_ID`; any edit under those trees reruns that script and rebuilds
release consumers. This explains broad fan-out structurally, but it does not establish what portion of the
reported loop took eight minutes. Use an unreported profile run to find the limiting compiler work, then measure
the exact mutation command on one cold and one warm cache after the host gate passes.
