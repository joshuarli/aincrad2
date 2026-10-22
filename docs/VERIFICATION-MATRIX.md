# Verification matrix captures

Matrix producers capture paired observations for registered boundaries. Their
reports remain **developmental and unqualified**; a successful capture does not
qualify an R8 row, a closing executable or a release. See
[verification status](VERIFICATION-STATUS.md) for the paused qualification work.

The report reader and accepted producer capabilities live in
[`matrix.rs`](../verification/adapter/src/matrix.rs). Unknown or historical
report formats cannot be treated as current evidence. These unsigned reports
bind observed files and results; they do not authenticate a publisher.

## Choose a producer

| Command | Subject and scope |
|---|---|
| `matrix-boundary` | A canonical case/control trace through the executing Rust adapter and the selected Lean oracle. |
| `matrix-release-init` | A39 refusal/control initialization against two existing retained release fixtures through both actual loaders. |
| `matrix-a42` | A stale-writer/current-owner pair through an actual server executable and a disposable PostgreSQL database. |

Build the adapter from the repository root:

```sh
cargo build --manifest-path verification/adapter/Cargo.toml --profile verif --bin a2-verification
```

Its default path is `verification/adapter/target/verif/a2-verification`; an
explicit Cargo target-directory override changes it. Each command takes
`--file REQUEST --root REPO`. Construct the request from the types and checked
fixtures below, using absolute paths to the selected files and repository.

## Ordinary boundary pairs

`BoundaryRequest` and `PairDefinition` in
[`matrix_boundary.rs`](../verification/adapter/src/matrix_boundary.rs)
own the request and pair formats. The authored examples live in
[`corpus/paired/`](../verification/corpus/paired/). Choose a registered
case/control pair with its canonical trace input and explicit contrast field.

The adapter must be the executing producer's actual bytes, and `REPO` must
be its canonical compile-time source root. This producer cannot run an
arbitrary adapter build or a relocated source tree. A server or Worldlab
executable cannot substitute for the adapter-linked subject.

The inspected release establishes compatibility. World/time calls compile
authored content from the adapter's source tree; battle calls use literal
parameters. The report does not establish that these calls consumed the
selected release packs. Source-tree identity and stability likewise do not
prove that an executable was built from those source bytes.

Peers initialize independently and retain their own state chains. A defined
transition refusal is comparable only when state is preserved without events.
Incomplete, unsupported or integrity-failed traces cannot supply completed
evidence; the wire contract is in [SPEC.md](../verification/protocol/SPEC.md).

## Retained release initialization

`ReleaseInitRequest`, `ReleaseInitDefinition` and fixture capture in
[`matrix_boundary.rs`](../verification/adapter/src/matrix_boundary.rs)
own this format and its size limits. Start with
[`a39-release-init-extra-payload.json`](../verification/corpus/paired/a39-release-init-extra-payload.json)
and the requests under
[`corpus/matrix/release-init/`](../verification/corpus/matrix/release-init/).

Both fixture directories must already exist beneath private, stable parents.
The producer captures their ordinary-file census and bytes; it neither repairs
nor materializes a malformed fixture. Missing payloads and undeclared files
reach both loaders unchanged. A fixture outside the supported capture bounds
or containing links, nested directories or special files is an unsupported
capture, not evidence that a loader refused it.

Both peers receive the request's explicit evidence root. Inherited root
selection is ignored and `A2_CARDINAL` is removed, preventing an implicit
compiler fallback. Only the selected fixture reference differs between case
and control; this demonstrates fixture selection, not a one-field artifact
mutation. The case must produce its independently authored named refusal on
both sides, while the control must apply on both.

The report records completed initialization calls. It does not claim a state
trace, build provenance or A40 retained-handle/archive/relocation coverage.
One request deadline covers launch, identity, all four replies and peer exits;
process cleanup has separate bounded termination budgets.

Persistent fixture additions, removals, replacements and byte changes fail
completion or re-admission. An adversarial write-and-restore between peer
reads remains outside the trusted-parent boundary.

## Actual server pair

`A42Request` and its checked examples in
[`matrix_server_cli.rs`](../verification/adapter/src/matrix_server_cli.rs)
own the request format. The producer is
[`matrix_server.rs`](../verification/adapter/src/matrix_server.rs).
It inspects the selected release and binds the actual server and executing
adapter bytes; on success the CLI prints the retained report's path and digest.

Use a dedicated disposable PostgreSQL database on `127.0.0.1`, without a
password in the URL. The producer migrates its schema and creates a fresh
realm. **The realm and database remain after success; partial state can remain
after failure.** The server has no realm-delete operation. Arrange disposal
of that database separately.

This command's lifecycle differs from `make verification-drills`, whose
workflow owns and attempts to remove its container and scratch directory.

## Host and input assumptions

The audited group supervisor supports Linux and requires a trusted kernel
`/proc` mount. macOS group workflows are refused pending descriptor/spawn
ordering review. Trusted recipes must not detach descendants or install a
foreign reaper or change signal policy during execution. Cleanup failures
remain evidence failures even if later cleanup succeeds.

Requests are bounded before parsing. Other selected pair, trace, source,
content and executable inputs may be captured in full without an aggregate
byte cap. Keep their parents trusted and stable throughout the run.
The implementation and bounds live in the source files above;
[`child_group.rs`](../verification/adapter/src/child_group.rs) owns process
supervision. See [trust boundaries](VERIFICATION-TRUST.md) for the shared
filesystem, host and evidence assumptions and
[operations](VERIFICATION-OPERATIONS.md) for dossier/reproduction workflows.
