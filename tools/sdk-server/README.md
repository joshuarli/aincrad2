# AincradBench setup

`make aincradbench-setup` provisions the pinned local tools, builds the matching iteration
binaries and release, creates isolated PostgreSQL databases, emits the five authored task
checkpoints, and stages Harbor tasks. It does not start a realm or contact a model provider.
The direct entry point is `tools/sdk-server/aincradbench-setup.sh`.

Place these three unchanged checkouts beside `aincrad2`:

```text
~/d/aincrad2/
~/d/h12tiny/
~/d/hyper-futures-lite/
~/d/h2-futures-lite/
```

The setup requires Linux x86_64 and the pinned `x86_64-unknown-linux-musl` Rust host because
Harbor task images need Linux executables. It reports this prerequisite before staging host
binaries. Run it on a matching Linux host when working from macOS. It installs the Bun and
Harbor versions pinned by their package manifests and puts Rust targets, package installs,
staged tasks, task checkpoints, immutable releases, and scratch beneath the repository's
`.work/` directory. It uses the pinned Rust toolchain through `kache` with two Cargo jobs by
default. `CARGO_BUILD_JOBS` can be set to a lower value when the host is constrained. The
three sibling network crates are required by the gateway build and are never changed.

On success, the command prints shell exports for `A2_SERVER_TEST_DATABASE`,
`AINCRADBENCH_DEMO_DATABASE`, `AINCRADBENCH_RELEASE`, `AINCRADBENCH_RELEASE_ID`,
`AINCRADBENCH_TARGET`, `AINCRADBENCH_HARBOR`, `AINCRADBENCH_BUN`, and the oracle,
wrong-strategy, and no-op task roots. The benchmark
and demo databases are `aincradbench` and `aincraddemo` inside the owned
`sdk-server-baseline` PostgreSQL container. Both databases are migrated; neither contains
an initialized realm. The test database is disposable. The demo database is separate so a
local profile demonstration cannot alter benchmark state.

Run setup in the current shell so the printed paths are available to later commands:

```sh
eval "$(tools/sdk-server/aincradbench-setup.sh)"
```

Run a deterministic Harbor task with Harbor's standard runner:

```sh
"$AINCRADBENCH_HARBOR" run --path "$AINCRADBENCH_ORACLE_TASKS/unknown-route" --agent oracle --model oracle
```

The corresponding wrong-strategy and no-op task paths are printed by setup. Their task
instructions, release, actor, seed, deadline, verifier, and command cap are identical to the
oracle task. The `forced-disconnect` task stays fail-closed until it can use the live gateway
disconnect harness; it cannot earn a reward from the offline session archive.

To run a two-profile local demo, open two terminals after setup. In the first, initialize a
fresh realm and run the loopback gateway through the local server bridge:

```sh
release="$AINCRADBENCH_RELEASE"
target="$AINCRADBENCH_TARGET/iteration"
database="$AINCRADBENCH_DEMO_DATABASE"
socket="$PWD/.work/tmp/sdk-server/aincradbench/demo.sock"
mkdir -p "$(dirname "$socket")"
"$target/a2-server" init "$database" aincradbench-demo "$release" 6100
"$target/a2-server" serve "$database" aincradbench-demo 5000 "$socket"
```

In that terminal, enter `claim alice 0` and `claim bob 1` after the server reports ready.
The second terminal starts the gateway:

```sh
"$AINCRADBENCH_TARGET/iteration/a2-gateway" \
  "$PWD/.work/tmp/sdk-server/aincradbench/demo.sock" 127.0.0.1:8080
```

The local server and gateway use the same `GameSession`, database, release, and actor
authority. They bind only to loopback. Realm initialization refuses to overwrite an existing
realm; use a new database and realm name for a fresh demo.

`tools/sdk-server/pg-baseline.sh status` reports the owned PostgreSQL container and test
URL. `stop` removes the container but retains its database files. `destroy` removes that
container and only `.work/tmp/sdk-server/baseline`; it is the cleanup command for this
fixture and deletes both fixture databases. Remove a staged benchmark tree only by naming
its printed path under `.work/tmp/sdk-server/aincradbench`. Never point the test variables at
an existing operator database or release.
