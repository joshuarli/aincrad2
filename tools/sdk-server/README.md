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
Harbor task images need Linux executables. Install the pinned Rust toolchain, `kache`, `mold`,
Python 3.12 or newer, `uv`, `jaq`, `curl`, `unzip`, and Docker Engine first. Run setup on a
matching Linux host when working from macOS. The `opencode2` CLI is optional; deterministic tasks
do not need it. Set `AINCRAD_OPENCODE2` to an explicit Linux x86_64 musl binary to stage one, or
set it to an empty string to skip it.

Setup installs the Bun and Harbor versions pinned by their package manifests. It puts Rust
targets, package installs, staged tasks, task checkpoints, immutable releases, and scratch
beneath the repository's `.work/` directory. It installs Docker Compose v5.6.0 into
`.work/tools/docker-config` and exports `DOCKER_CONFIG` so Harbor can run its Docker environments
without changing the host's Docker configuration. It uses the pinned Rust toolchain through
`kache` with two Cargo jobs by default. Set `CARGO_BUILD_JOBS` lower when the host is constrained.
The three sibling network crates are required by the gateway build and are never changed.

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

Run setup once and save its shell exports under `.work/`. Source that file in each terminal that
uses the staged tools:

```sh
set -euo pipefail
setup_exports="$PWD/.work/tmp/sdk-server/aincradbench/setup.env"
mkdir -p "$(dirname "$setup_exports")"
eval "$(make aincradbench-setup | tee "$setup_exports")"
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

To run a two-profile local demo, prepare a fresh realm in the isolated demo database. The fixture
preparer claims Alice and Bob and advances the realm to 15 seconds before their shared decision
cutoff. The following command starts the server and gateway as soon as preparation finishes, then
runs the SDK example inside the decision window. This is laboratory setup; the server still uses
normal 1:1 simulation pacing.

```sh
set -euo pipefail
source "$PWD/.work/tmp/sdk-server/aincradbench/setup.env"
demo_realm="aincradbench-demo-$(date +%s%N)"
demo_prepared="$PWD/.work/tmp/sdk-server/aincradbench/demo-prepared.json"
rm -f "$demo_prepared"
read -r demo_seed alice_profile alice_actor bob_profile bob_actor < <(
  python3 - "$PWD/benchmarks/aincrad/tasks/forced-disconnect/task.toml" <<'PY'
import sys
import tomllib

with open(sys.argv[1], "rb") as task_file:
    scenario = tomllib.load(task_file)["metadata"]["aincrad"]
print(scenario["seed"], scenario["alice_profile"], scenario["actor"], scenario["bob_profile"], scenario["bob_actor"])
PY
)
"$AINCRADBENCH_TARGET/iteration/aincrad-fixture-prepare" \
  --server-binary "$AINCRADBENCH_TARGET/iteration/a2-server" \
  --database-url "$AINCRADBENCH_DEMO_DATABASE" \
  --release "$AINCRADBENCH_RELEASE" \
  --realm "$demo_realm" \
  --seed "$demo_seed" \
  --alice-profile "$alice_profile" \
  --alice-actor "$alice_actor" \
  --bob-profile "$bob_profile" \
  --bob-actor "$bob_actor" \
  --prepared-state "$demo_prepared"
target="$AINCRADBENCH_TARGET/iteration"
alice_profile="$(jaq -r '.alice.profile' "$demo_prepared")"
expiry_minute="$(jaq -r '.alice_opportunity.cutoff.minute + 1' "$demo_prepared")"
socket="$PWD/.work/tmp/sdk-server/aincradbench/$demo_realm.sock"
logs="$PWD/.work/tmp/sdk-server/aincradbench/$demo_realm"
mkdir -p "$logs"
server_pid=
gateway_pid=
cleanup_done=0
cleanup_demo() {
  [[ "$cleanup_done" == 0 ]] || return 0
  cleanup_done=1
  for pid in "$gateway_pid" "$server_pid"; do
    if [[ -n "$pid" ]] && kill -0 "$pid" 2>/dev/null; then
      kill -TERM "$pid" 2>/dev/null || true
    fi
  done
  for pid in "$gateway_pid" "$server_pid"; do
    if [[ -n "$pid" ]]; then
      wait "$pid" 2>/dev/null || true
    fi
  done
}
stop_on_signal() {
  local status=$1
  cleanup_demo
  exit "$status"
}
trap cleanup_demo EXIT
trap 'stop_on_signal 130' INT
trap 'stop_on_signal 143' TERM
"$target/a2-server" serve "$AINCRADBENCH_DEMO_DATABASE" "$demo_realm" 5000 "$socket" >"$logs/server.log" 2>&1 &
server_pid=$!
for attempt in $(seq 1 100); do
  [[ -S "$socket" ]] && break
  kill -0 "$server_pid" 2>/dev/null || { cat "$logs/server.log"; exit 1; }
  sleep 0.1
done
[[ -S "$socket" ]] || { cat "$logs/server.log"; exit 1; }
"$target/a2-gateway" "$socket" 127.0.0.1:8080 >"$logs/gateway.log" 2>&1 &
gateway_pid=$!
for attempt in $(seq 1 100); do
  if python3 -c 'import socket; socket.create_connection(("127.0.0.1", 8080), timeout=1).close()' 2>/dev/null; then
    break
  fi
  kill -0 "$gateway_pid" 2>/dev/null || { cat "$logs/gateway.log"; exit 1; }
  sleep 0.1
done
if ! python3 -c 'import socket; socket.create_connection(("127.0.0.1", 8080), timeout=1).close()' 2>/dev/null; then
  cat "$logs/gateway.log"
  exit 1
fi
(
  cd "$PWD/.work/tmp/sdk-server/aincradbench/sdk"
  A2_GATEWAY_URL=http://127.0.0.1:8080 \
    "$AINCRADBENCH_BUN" --bun run examples/agent-journey.ts \
    "$demo_realm" "$alice_profile" "$expiry_minute"
)
```

The runner stops at its simulation expiry and may report an accepted activity as pending. Raise
the expiry minute if you want to wait longer for Travel to finish. Ctrl-C or `SIGTERM` aborts the
runner and closes the SDK; both background services stop when the shell exits. Use a new realm
name for every demo because realm initialization never overwrites existing state.

`tools/sdk-server/pg-baseline.sh status` reports the owned PostgreSQL container and test
URL. `stop` removes the container but retains its database files. `destroy` removes that
container and only `.work/tmp/sdk-server/baseline`; it is the cleanup command for this
fixture and deletes both fixture databases. Remove a staged benchmark tree only by naming
its printed path under `.work/tmp/sdk-server/aincradbench`. Never point the test variables at
an existing operator database or release.
