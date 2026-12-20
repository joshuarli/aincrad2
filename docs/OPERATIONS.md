# Local operations

## Try the laboratory from a source checkout

Obtain a checkout and run the bootstrap:

```sh
git clone https://github.com/joshuarli/aincrad2.git
cd aincrad2
scripts/setup-dev
. "$HOME/.cargo/env"   # only if setup just installed rustup
make check ci
```

On a prepared native Linux musl host, Make selects the explicit Rust host
target so Cargo builds host proc macros separately from static binaries.
For direct Cargo commands export `CARGO_BUILD_TARGET=x86_64-unknown-linux-musl`
or `aarch64-unknown-linux-musl` to match `rustc -vV`. Insert that triple
between `target/` and the profile in binary paths below.

Build a release and its consumer in the same checkout. Cargo also reads
ancestor configuration in nested worktrees under `.work/wt/`. Repeated target
flags change engine identity even when the tracked causal sources match.

`scripts/setup-dev` is safe to rerun; `make setup` runs it once `make` exists. On Ubuntu it installs these
packages with `apt-get`, using `sudo` when not root; it refuses other Linux distributions,
which need the same packages installed by hand:

| Package | Consumer |
|---|---|
| `make` | the porcelain in `Makefile` |
| `build-essential` | `cc`, the linker driver, and the C builds in `zstd-sys` and `blake3` |
| `git`, `ca-certificates`, `curl` | the clone, the rustup installer and crates.io |
| `musl` | the dynamic loader for the owned Mold binary |
| `python3` | extracting the Mold archive and reading the run's code identity |

It then installs Mold 3.0.0 into `/usr/local` from the owned tar.xz release, checked
against its published SHA-256, unless `ld.mold` 3 or later is already on `PATH`: `.cargo/config.toml`
passes `-fuse-ld=mold` on Linux, the build needs Mold 3 or later, and Ubuntu 24.04 packages 2.30.
On any host it then installs rustup if it is missing, the toolchain pinned in
`rust-toolchain.toml`, and the crates in `Cargo.lock`.

The `kache` rustc wrapper is optional: with it on `PATH`, set `RUSTC_WRAPPER=kache` to share
compiled crates across worktrees.

`make run SEED=1 DAYS=90` builds the local iteration tool and saves the simulation
and profile under a new `runs/run.*` directory. Only use `make history` when you want
to generate and serve the page. For CLI
inspection, use `target/iteration/worldlab --help`.

## Command-line help

`a2-cardinal`, `a2-cards`, `battlelab` and `worldlab` follow the same
help contract. `TOOL --help` (or `-h`, on any command and after any arguments) prints the complete
reference to standard output and exits 0: usage, every command with its arguments, options and a
description, the common options, one `Examples:` line per command, and the owned-tool footer
once at the end (`crates/help/src/lib.rs`, one definition for all four). A bare `TOOL` prints the same
text and exits 0. Help works offline: it does not read a run or write
a file. A usage error (an unknown command or option, a missing or surplus argument) prints a message
naming the argument and the `--help` hint to standard error and exits 2; a runtime failure exits 1.
The help text is a hand-written declaration beside each parser, and each crate's `tests/help.rs` runs the built executable against the contract in
`crates/help/src/contract.rs`; unit tests parse every documented example with the real parser.

`worldlab run` and `worldlab world` accept experimental `--barrier` (parked by
[D226](DECISIONS.md#d226--close-the-streaming-world-campaign-on-the-serial-path): it changes behaviour and is not faster than serial); set `A2_WORKERS` to a
positive worker budget. Saved mode and pending turns survive restore. Restored worlds use
one worker until the caller changes the budget; worker counts do not enter saved hashes.
Run format 31 and snapshot format 84 refuse older files, which need their preserved executable.

The current versions are protocol 50, session format 6 and world save format 84; their owners are
`PROTOCOL_VERSION` in `crates/protocol/src/lib.rs`, `SESSION_FORMAT` in `crates/runtime/src/lib.rs`
and `SAVE_FORMAT` in `crates/sim/src/world.rs`. Session and world restoration reject a mismatched
format.

## Development loop

From the workspace root, plain Cargo builds select the simulation, content
compiler and worldlab.
Use explicit packages for isolated checks and `--workspace --all-features`
for full qualification. A changed workspace manifest changes engine identity.
Rebuild native releases from the same sources as their consumers.

Cheapest first; each is a subset of the next, and only `make ci` is the gate.
`make determinism` checks repeatability, not gameplay quality; judge intended behavior
drift with multi-seed `worldlab batch` and `worldlab compare`. A single seed is only a
smoke run. The gate keeps no pinned baseline hashes, so intentional behavior changes do
not need an acknowledgement step ([architecture.md](architecture.md) §9).

For bounded source-based checks, use the [tiered gate planner](VERIFICATION-GATES.md).
It never falls back to `make quick`, `make test` or `make ci`. Run those Make targets
directly when you intend the full manual checks.

- Use `make quick` for core edits. It runs `make check` and the exact tests in
  `QUICK_TESTS` for scheduler ordering, input validation, replay, subjective
  decisions, combat, XP, guilds, conservation, content and experiment results.
  Missing, renamed or ignored selectors fail the check. It uses Cargo's test
  profile with debug symbols off by default and keeps debug assertions.
- Add the regression for the behavior you changed. For example,
  `CARGO_PROFILE_TEST_DEBUG=0 cargo test -p a2-sim --lib guild_admin_tests`
  runs the guild administration cases. Use `make bench-edit` for the Python
  experiment driver.
- Reserve `make test` and `make ci` for explicit full qualification, including
  presentation checks. To check every test target without running
  it, use `cargo check --workspace --all-features --tests`.

### Isolated allocation-audit tests

The allocation-audit crate depends only on `std`, so its unit tests can compile without
building or linking the workspace. They instantiate the wrapper directly rather than
installing a global allocator, keeping test-harness allocations out of the counts. Run
this from the repository root; `kache` must be on `PATH` and rustup must have installed
the pinned compiler. The fourteen tests cover allocator forwarding, alignment, zeroing
and resizing, request counts, nested phases and exclusions, reset and unwind behavior,
thread isolation, scheduler nesting and overflow aborts.

```sh
mkdir -p .work/tmp
export TMPDIR="$PWD/.work/tmp"
test_compiler="$(rustup which rustc)"
case "$(uname -s)" in
  Linux)
    kache "$test_compiler" --edition=2024 --test crates/allocation-audit/src/lib.rs \
      -C link-arg=-fuse-ld=mold -o .work/tmp/a2-allocation-audit-tests
    ;;
  *)
    kache "$test_compiler" --edition=2024 --test crates/allocation-audit/src/lib.rs \
      -o .work/tmp/a2-allocation-audit-tests
    ;;
esac
.work/tmp/a2-allocation-audit-tests
```

Keep large shared fixtures out of `QUICK_TESTS`. To reduce their cost, share the expensive world through a `OnceLock`, run independent seeds or compile cases
side by side with `std::thread::scope` (as `crate::tests::each_in_parallel` does in
`a2-cardinal`), and keep the assertion the same.

### Reference runs

`make refs` (or `scripts/refs.sh [N]`) builds the iteration `worldlab`, copies it to
`runs/refN/worldlab`, and makes seeds 1, 3 and 5 at 100 people for 30 days, 200 for 60 days and
200 for 60 days as `runs/refN/r1`, `r3`, `r5`, side by side. A run that is already complete is
kept, an interrupted one is made again, and `runs/refN/DONE` is written last; the script prints
one `REFS ...` line with the paths and the commit. After a record-format change make a new N.
Re-render a ref with its own program: `runs/refN/worldlab history runs/refN/r3 --assets
crates/worldlab/src/report -o runs/refN/h.html`.

### Worktree builds

Keep Cargo targets local to each worktree; a shared `CARGO_TARGET_DIR` makes builds interfere.
`make clean` removes local Cargo output. Use `make clean-runs` separately to
remove simulation runs and batches.

`make clean-incremental` removes incremental caches while keeping built binaries. Run
`cargo clean --profile iteration-test` to remove the iteration test artifacts.
