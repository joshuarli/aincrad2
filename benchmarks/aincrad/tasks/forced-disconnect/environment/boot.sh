#!/bin/bash
set -euo pipefail
export PATH="/sbin:/usr/sbin:$PATH"

realm=@AINCRAD_REALM@
seed=@AINCRAD_SEED@
alice_profile=@AINCRAD_ALICE_PROFILE@
actor=@AINCRAD_ACTOR@
bob_profile=@AINCRAD_BOB_PROFILE@
bob_actor=@AINCRAD_BOB_ACTOR@
database_url=postgres://aincrad@127.0.0.1:5432/aincradbench
data_dir="/var/lib/aincrad/$realm"
socket_path="/run/aincrad/$realm.sock"
postgres_data="${PGDATA:-/var/lib/postgresql/data}"
server_log=/var/lib/aincrad/a2-server.log
gateway_log=/var/lib/aincrad/a2-gateway.log
gateway_pid=
launcher_pid=
proxy_pid=
postgres_started=0
verifier_marker="$data_dir/verifier-running"
services_stopped=0

stop_services() {
  if [ "$services_stopped" -eq 1 ]; then
    return 0
  fi
  services_stopped=1
  for pid in "$proxy_pid" "$gateway_pid" "$launcher_pid"; do
    if [ -n "$pid" ] && kill -0 "$pid" 2>/dev/null; then
      kill -TERM "$pid" 2>/dev/null || true
    fi
  done
  for pid in "$proxy_pid" "$gateway_pid" "$launcher_pid"; do
    if [ -n "$pid" ]; then
      wait "$pid" 2>/dev/null || true
    fi
  done
  if [ "$postgres_started" -eq 1 ]; then
    su-exec postgres pg_ctl -D "$postgres_data" -m fast -w -t 5 stop
  fi
}

on_exit() {
  local status=$?
  trap - EXIT TERM INT
  if ! stop_services; then
    status=1
  fi
  exit "$status"
}

on_signal() {
  local status=$1
  trap - EXIT TERM INT
  if ! stop_services; then
    printf '%s\n' "service cleanup failed during signal shutdown" >&2
  fi
  exit "$status"
}

trap on_exit EXIT
trap 'on_signal 143' TERM
trap 'on_signal 130' INT

mkdir -p "$data_dir" /run/aincrad
mkdir -p "$postgres_data"
chown postgres:postgres "$postgres_data"
if [ ! -s "$postgres_data/PG_VERSION" ]; then
  su-exec postgres initdb -D "$postgres_data" --username=postgres --encoding=UTF8 --locale=C --auth-local=trust --auth-host=trust
fi
su-exec postgres pg_ctl -D "$postgres_data" -o "-h 127.0.0.1 -p 5432" -l "$postgres_data/server.log" -w start
postgres_started=1
if ! psql -h 127.0.0.1 -U postgres -tAc "SELECT 1 FROM pg_roles WHERE rolname='aincrad'" | grep -q 1; then
  createuser -h 127.0.0.1 -U postgres --login aincrad
fi
if ! psql -h 127.0.0.1 -U postgres -tAc "SELECT 1 FROM pg_database WHERE datname='aincradbench'" | grep -q 1; then
  createdb -h 127.0.0.1 -U postgres --owner=aincrad aincradbench
fi

/opt/aincrad/bin/aincrad-fixture-prepare \
  --server-binary /opt/aincrad/bin/a2-server \
  --database-url "$database_url" \
  --release /opt/aincrad/release \
  --realm "$realm" \
  --seed "$seed" \
  --alice-profile "$alice_profile" \
  --alice-actor "$actor" \
  --bob-profile "$bob_profile" \
  --bob-actor "$bob_actor" \
  --prepared-state "$data_dir/prepared.json"
rm /opt/aincrad/bin/aincrad-fixture-prepare

/opt/aincrad/bin/a2-gateway "$socket_path" 127.0.0.1:8080 >"$gateway_log" 2>&1 &
gateway_pid=$!
for attempt in $(seq 1 100); do
  if python3 -c 'import socket; socket.create_connection(("127.0.0.1", 8080), timeout=1).close()' 2>/dev/null; then
    break
  fi
  if ! kill -0 "$gateway_pid" 2>/dev/null; then
    cat "$gateway_log"
    exit 1
  fi
  sleep 0.1
done
if ! python3 -c 'import socket; socket.create_connection(("127.0.0.1", 8080), timeout=1).close()' 2>/dev/null; then
  cat "$gateway_log"
  exit 1
fi

launch_writer() {
  local writer_pid=
  stop_writer() {
    if [ -n "$writer_pid" ] && kill -0 "$writer_pid" 2>/dev/null; then
      kill -TERM "$writer_pid" 2>/dev/null || true
      wait "$writer_pid" 2>/dev/null || true
    fi
  }
  trap stop_writer TERM INT
  while [ ! -e "/run/aincrad/start-$realm" ]; do
    sleep 0.1
  done
  /opt/aincrad/bin/a2-server serve "$database_url" "$realm" 60000 "$socket_path" >"$server_log" 2>&1 &
  writer_pid=$!
  for attempt in $(seq 1 200); do
    if [ -S "$socket_path" ]; then
      wait "$writer_pid"
      return $?
    fi
    if ! kill -0 "$writer_pid" 2>/dev/null; then
      wait "$writer_pid"
      return $?
    fi
    sleep 0.1
  done
  cat "$server_log"
  stop_writer
  return 1
}

launch_writer >"$server_log" 2>&1 &
launcher_pid=$!
/usr/local/bin/bun run /opt/aincrad/fault-proxy-supervisor.ts > /var/lib/aincrad/fault-proxy.log 2>&1 &
proxy_pid=$!

for attempt in $(seq 1 100); do
  if python3 -c 'import urllib.request; urllib.request.urlopen("@AINCRAD_GATEWAY_URL@/healthz", timeout=1).read()' 2>/dev/null; then
    break
  fi
  if ! kill -0 "$proxy_pid" 2>/dev/null; then
    cat /var/lib/aincrad/fault-proxy.log
    exit 1
  fi
  sleep 0.1
done
if ! python3 -c 'import urllib.request; urllib.request.urlopen("@AINCRAD_GATEWAY_URL@/healthz", timeout=1).read()' 2>/dev/null; then
  cat /var/lib/aincrad/fault-proxy.log
  exit 1
fi

while kill -0 "$gateway_pid" 2>/dev/null && kill -0 "$launcher_pid" 2>/dev/null && kill -0 "$proxy_pid" 2>/dev/null; do
  sleep 1
done
if [ -e "$verifier_marker" ] && kill -0 "$gateway_pid" 2>/dev/null && kill -0 "$proxy_pid" 2>/dev/null; then
  wait "$launcher_pid" 2>/dev/null || true
  while kill -0 "$gateway_pid" 2>/dev/null && kill -0 "$proxy_pid" 2>/dev/null; do
    sleep 1
  done
  cat "$server_log" "$gateway_log" /var/lib/aincrad/fault-proxy.log
  exit 0
fi
cat "$server_log" "$gateway_log" /var/lib/aincrad/fault-proxy.log
exit 1
