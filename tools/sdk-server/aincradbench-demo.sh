#!/usr/bin/env bash
set -euo pipefail

script_dir="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
repo_root="$(git -C "$script_dir" rev-parse --show-toplevel)"
git_common_dir="$(git -C "$repo_root" rev-parse --path-format=absolute --git-common-dir)"
work_root="$(dirname "$git_common_dir")/.work"
output_root="$work_root/tmp/sdk-server/aincradbench"
setup_exports="$output_root/setup.env"
prepared_state="$output_root/demo-prepared.json"

fail() {
  printf '%s\n' "$1" >&2
  exit 1
}

(( $# <= 1 )) || fail "usage: $0 [minutes-after-cutoff (1-4)]"
minutes_after_cutoff="${1:-1}"
[[ "$minutes_after_cutoff" =~ ^[1-4]$ ]] || fail "minutes-after-cutoff must be between 1 and 4"

[[ -f "$setup_exports" ]] || fail "run make aincradbench-setup first"
setup_environment="$(<"$setup_exports")"
eval "$setup_environment"
unset setup_environment
command -v python3 >/dev/null || fail "install Python 3.12 or newer"
command -v jaq >/dev/null || fail "install jaq"
command -v timeout >/dev/null || fail "install GNU coreutils timeout"
export TMPDIR="$output_root/tmp"
export BUN_INSTALL_CACHE_DIR="$work_root/tools/bun/cache"
mkdir -p "$TMPDIR" "$BUN_INSTALL_CACHE_DIR"

read -r seed alice_profile alice_actor bob_profile bob_actor < <(
  python3 - "$repo_root/benchmarks/aincrad/tasks/forced-disconnect/task.toml" <<'PY'
import sys
import tomllib

with open(sys.argv[1], "rb") as task_file:
    task = tomllib.load(task_file)["metadata"]["aincrad"]
print(task["seed"], task["alice_profile"], task["actor"], task["bob_profile"], task["bob_actor"])
PY
)

realm="aincradbench-demo-$(date +%s%N)"
socket="./$realm.sock"
log_root="$output_root/$realm"
sdk_root="$output_root/sdk"
target="$AINCRADBENCH_TARGET/iteration"
fixture_prepare="$target/aincrad-fixture-prepare"
server="$target/a2-server"
gateway="$target/a2-gateway"
bun="$AINCRADBENCH_BUN"

[[ -x "$fixture_prepare" ]] || fail "missing $fixture_prepare; run make aincradbench-setup"
[[ -x "$server" ]] || fail "missing $server; run make aincradbench-setup"
[[ -x "$gateway" ]] || fail "missing $gateway; run make aincradbench-setup"
[[ -x "$bun" ]] || fail "missing $bun; run make aincradbench-setup"
[[ -d "$sdk_root" ]] || fail "missing staged SDK at $sdk_root; run make aincradbench-setup"

mkdir -p "$log_root"
rm -f "$prepared_state"
"$fixture_prepare" \
  --server-binary "$server" \
  --database-url "$AINCRADBENCH_DEMO_DATABASE" \
  --release "$AINCRADBENCH_RELEASE" \
  --realm "$realm" \
  --seed "$seed" \
  --alice-profile "$alice_profile" \
  --alice-actor "$alice_actor" \
  --bob-profile "$bob_profile" \
  --bob-actor "$bob_actor" \
  --prepared-state "$prepared_state"

expiry_minute="$(jaq -r ".alice_opportunity.cutoff.minute + $minutes_after_cutoff" "$prepared_state")"
alice_profile="$(jaq -r '.alice.profile' "$prepared_state")"
bob_profile="$(jaq -r '.bob.profile' "$prepared_state")"
server_pid=
gateway_pid=
alice_pid=
bob_pid=
cleanup_done=0

cleanup_demo() {
  local active_children
  local attempt
  [[ "$cleanup_done" == 0 ]] || return 0
  cleanup_done=1
  for pid in "$alice_pid" "$bob_pid" "$gateway_pid" "$server_pid"; do
    if child_running "$pid"; then
      kill -TERM "$pid" 2>/dev/null || true
    fi
  done
  for ((attempt = 0; attempt < 50; attempt += 1)); do
    active_children=0
    for pid in "$alice_pid" "$bob_pid" "$gateway_pid" "$server_pid"; do
      if child_running "$pid"; then
        active_children=1
        break
      fi
    done
    ((active_children == 0)) && break
    sleep 0.1
  done
  for pid in "$alice_pid" "$bob_pid" "$gateway_pid" "$server_pid"; do
    if child_running "$pid"; then
      kill -KILL "$pid" 2>/dev/null || true
    fi
  done
  for pid in "$alice_pid" "$bob_pid" "$gateway_pid" "$server_pid"; do
    if [[ -n "$pid" ]]; then
      wait "$pid" 2>/dev/null || true
    fi
  done
}

child_running() {
  local wanted_pid=$1
  local running_pid
  [[ -n "$wanted_pid" ]] || return 1
  while IFS= read -r running_pid; do
    [[ "$running_pid" == "$wanted_pid" ]] && return 0
  done < <(jobs -pr)
  return 1
}

stop_on_signal() {
  local status=$1
  cleanup_demo
  exit "$status"
}

trap cleanup_demo EXIT
trap 'stop_on_signal 130' INT
trap 'stop_on_signal 143' TERM

cd "$output_root"
"$server" serve "$AINCRADBENCH_DEMO_DATABASE" "$realm" 5000 "$socket" >"$log_root/server.log" 2>&1 &
server_pid=$!
for ((attempt = 0; attempt < 100; attempt += 1)); do
  [[ -S "$socket" ]] && break
  child_running "$server_pid" || { cat "$log_root/server.log" >&2; fail "a2-server stopped before creating its socket"; }
  sleep 0.1
done
[[ -S "$socket" ]] || { cat "$log_root/server.log" >&2; fail "a2-server did not create its socket"; }

"$gateway" "$socket" 127.0.0.1:8080 >"$log_root/gateway.log" 2>&1 &
gateway_pid=$!
for ((attempt = 0; attempt < 100; attempt += 1)); do
  if python3 -c 'import socket; socket.create_connection(("127.0.0.1", 8080), timeout=1).close()' 2>/dev/null; then
    break
  fi
  child_running "$gateway_pid" || { cat "$log_root/gateway.log" >&2; fail "a2-gateway stopped before accepting connections"; }
  sleep 0.1
done
if ! python3 -c 'import socket; socket.create_connection(("127.0.0.1", 8080), timeout=1).close()' 2>/dev/null; then
  cat "$log_root/gateway.log" >&2
  fail "a2-gateway did not accept connections"
fi

cd "$sdk_root"
A2_GATEWAY_URL=http://127.0.0.1:8080 \
  timeout --signal=TERM --kill-after=5s 300s \
  "$bun" --bun run examples/agent-journey.ts "$realm" "$alice_profile" "$expiry_minute" \
  >"$log_root/$alice_profile.log" 2>&1 &
alice_pid=$!
A2_GATEWAY_URL=http://127.0.0.1:8080 \
  timeout --signal=TERM --kill-after=5s 300s \
  "$bun" --bun run examples/agent-journey.ts "$realm" "$bob_profile" "$expiry_minute" \
  >"$log_root/$bob_profile.log" 2>&1 &
bob_pid=$!

set +e
wait "$alice_pid"
alice_status=$?
if ((alice_status != 0)); then
  kill -TERM "$bob_pid" 2>/dev/null || true
fi
wait "$bob_pid"
bob_status=$?
set -e

cat "$log_root/$alice_profile.log" "$log_root/$bob_profile.log"
if ((alice_status != 0 || bob_status != 0)); then
  printf 'demo clients failed: %s=%s %s=%s\n' "$alice_profile" "$alice_status" "$bob_profile" "$bob_status" >&2
  exit 1
fi
