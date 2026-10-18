# AincradBench setup

`make aincradbench-setup` provisions the pinned local tools, builds the matching iteration
binaries and release, creates isolated PostgreSQL databases, emits the four offline task
checkpoints, and stages Harbor tasks. The forced-disconnect task prepares its realm inside
its own disposable Harbor environment. Setup does not start a host realm or contact a model
provider.
The direct entry point is `tools/sdk-server/aincradbench-setup.sh`.

Place these three unchanged checkouts beside `aincrad2`:

```text
~/d/aincrad2/
~/d/h12tiny/
~/d/hyper-futures-lite/
~/d/h2-futures-lite/
```

The setup requires Linux x86_64 and the pinned `x86_64-unknown-linux-musl` Rust host because
Harbor task images need Linux executables. The `opencode2` CLI is optional; deterministic tasks
do not need it. Set `AINCRAD_OPENCODE2` to an explicit Linux x86_64 musl binary to stage one, or
set it to an empty string to skip it. Run setup on a matching Linux host when working from macOS.
It installs the Bun and
Harbor versions pinned by their package manifests and puts Rust targets, package installs,
staged tasks, task checkpoints, immutable releases, and scratch beneath the repository's
`.work/` directory. It installs Docker Compose v5.6.0 into `.work/tools/docker-config` and
exports `DOCKER_CONFIG` so Harbor can run its Docker environments without changing the host's
Docker configuration. It uses the pinned Rust toolchain through `kache` with two Cargo jobs by
default. `CARGO_BUILD_JOBS` can be set to a lower value when the host is constrained. The
three sibling network crates are required by the gateway build and are never changed.

On success, the command prints shell exports for `A2_SERVER_TEST_DATABASE`,
`AINCRADBENCH_DEMO_DATABASE`, `AINCRADBENCH_RELEASE`, `AINCRADBENCH_RELEASE_ID`,
`AINCRADBENCH_TARGET`, `AINCRAD_PG_CONTAINER`, `DOCKER_CONFIG`, `AINCRADBENCH_HARBOR`,
`AINCRADBENCH_BUN`, `AINCRADBENCH_JOBS`,
and the oracle, wrong-strategy, and no-op task roots. The benchmark
and demo databases are `aincradbench` and `aincraddemo` inside the owned
`sdk-server-baseline` PostgreSQL container. Both databases are migrated; neither contains
an initialized realm. The test database is disposable. The demo database is separate so a
local profile demonstration cannot alter benchmark state.

For setup from a separate clean clone while the main fixture is running, set
`AINCRAD_PG_CONTAINER=sdk-server-baseline-clean`. This uses an independent
`.work/tmp/sdk-server/baseline-clean` data directory and avoids reusing the main fixture.

Run setup in the current shell so the printed paths are available to later commands:

```sh
eval "$(make aincradbench-setup)"
```

Run deterministic trials with Harbor's standard runner. Each strategy is staged as an
otherwise identical task and keeps Harbor responsible for scheduling and verification:

```sh
"$AINCRADBENCH_HARBOR" run --path "$AINCRADBENCH_ORACLE_TASKS/unknown-route" --agent oracle --n-concurrent 1 --jobs-dir "$AINCRADBENCH_JOBS/oracle-unknown-route"
"$AINCRADBENCH_HARBOR" run --path "$AINCRADBENCH_WRONG_TASKS/unknown-route" --agent oracle --n-concurrent 1 --jobs-dir "$AINCRADBENCH_JOBS/wrong-unknown-route"
"$AINCRADBENCH_HARBOR" run --path "$AINCRADBENCH_NOOP_TASKS/unknown-route" --agent oracle --n-concurrent 1 --jobs-dir "$AINCRADBENCH_JOBS/noop-unknown-route"
```

The corresponding wrong-strategy and no-op task paths are printed by setup. Their task
instructions, release, actor, seed, deadline, verifier, and command cap are identical to the
oracle task. The `forced-disconnect` task uses its live loopback gateway and a disposable
PostgreSQL server in the Harbor environment; its verifier checks durable recovery state.

The scripted oracle and negative controls make no model calls. For a separately requested model
trial, inspect the standalone model list and choose a model advertised there. Setup can run
without `opencode2`; the custom agent fails clearly if selected without it. The adapter fetches
the current Models.dev cost record before installation and immediately before the run, and
refuses models with missing or nonzero prices. A rate-limit event ends the run and Harbor retries
are disabled:

```sh
opencode2 models --standalone
read -r -p 'Enter one model exactly as listed above: ' model
opencode2 models --standalone | rg -Fx "$model"
PYTHONPATH="$PWD/benchmarks/aincrad${PYTHONPATH:+:$PYTHONPATH}" \
  "$AINCRADBENCH_HARBOR" run \
  --path "$AINCRADBENCH_ORACLE_TASKS/unknown-route" \
  --agent aincrad_harbor.opencode2:OpenCode2 \
  --model "$model" \
  --agent-kwarg "verified_free_model=$model" \
  --max-retries 0 \
  --n-concurrent 1 \
  --jobs-dir "$AINCRADBENCH_JOBS/model-trial-unknown-route"
```

The adapter requires the explicit model and matching `verified_free_model`, checks that the
task image advertises it through `opencode2 models --standalone`, and rejects any provider/model
identity reported by the session if it differs. Its agent execution limit is five minutes.
OpenCode state stays under
`/solution/.work/opencode`; its native JSONL session is captured in Harbor's agent log.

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
