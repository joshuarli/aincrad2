#!/usr/bin/env bash
set -euo pipefail

root=$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)
cd "$root"

state=${A2_MVP_STATE:-$root/.work/mvp}
release_root="$root/target/mvp"
release_current="$release_root/current"
release_override=${A2_MVP_RELEASE:-}
release=""
db=${A2_MVP_DATABASE_URL:-postgres://aincrad@127.0.0.1:55433/aincrad}
realm=${A2_MVP_REALM:-tolbana-mvp}
seed=${A2_MVP_SEED:-1}
profile=${A2_MVP_PROFILE:-mvp-kirito}
peer_profile=${A2_MVP_PROFILE_2:-mvp-guest}
gateway_port=${A2_MVP_GATEWAY_PORT:-8787}
lag_ms=${A2_MVP_SERVER_LAG_MS:-5000}
server_bin="$root/target/iteration/a2-server"
gateway_bin="$root/target/iteration/a2-gateway"
cardinal_bin="$root/target/iteration/a2-cardinal"
compose="$root/mvp/compose.yaml"
socket="$state/writer.sock"
commands="$state/commands"
server_log="$state/server.log"
gateway_log="$state/gateway.log"
server_pid="$state/server.pid"
feeder_pid="$state/feeder.pid"
gateway_pid="$state/gateway.pid"
gateway_url="http://127.0.0.1:$gateway_port"
profile_url="$gateway_url/v1/realms/$realm/profiles/$profile"
catalog="$root/client/public/scene/catalog.json"

resolve_release() {
  if [ -n "$release_override" ]; then
    case $release_override in /*) release=$release_override ;; *) release="$root/$release_override" ;; esac
  elif [ -f "$release_current" ]; then
    release=$(cat "$release_current")
  else
    release=""
  fi
}

say() { printf '%s\n' "$*"; }
die() { printf 'mvp: %s\n' "$*" >&2; exit 1; }
have() { command -v "$1" >/dev/null 2>&1; }

ensure_paths() {
  mkdir -p "$state" "$root/.work/tmp" "$release_root"
  local exclude
  exclude=$(git rev-parse --path-format=absolute --git-path info/exclude)
  if ! grep -qxF '/.work/' "$exclude" 2>/dev/null; then
    printf '/.work/\n' >>"$exclude"
  fi
}

build_tools() {
  ensure_paths
  if [ ! -x "$server_bin" ] || [ ! -x "$gateway_bin" ] || [ ! -x "$cardinal_bin" ] || [ "${MVP_REBUILD_TOOLS:-0}" = 1 ]; then
    say "building the MVP tools"
    if have kache; then
      RUSTC_WRAPPER=kache TMPDIR="$root/.work/tmp" cargo build --profile iteration -p a2-server -p a2-gateway -p a2-cardinal
    else
      TMPDIR="$root/.work/tmp" cargo build --profile iteration -p a2-server -p a2-gateway -p a2-cardinal
    fi
  fi
  [ -x "$server_bin" ] || die "missing $server_bin"
  [ -x "$gateway_bin" ] || die "missing $gateway_bin"
  [ -x "$cardinal_bin" ] || die "missing $cardinal_bin"
}

build_cardinal() {
  ensure_paths
  if have kache; then
    RUSTC_WRAPPER=kache TMPDIR="$root/.work/tmp" cargo build --profile iteration -p a2-cardinal
  else
    TMPDIR="$root/.work/tmp" cargo build --profile iteration -p a2-cardinal
  fi
  [ -x "$cardinal_bin" ] || die "missing $cardinal_bin"
}

release_id() {
  resolve_release
  [ -n "$release" ] && [ -f "$release/release.json" ] || die "no MVP release; run make mvp-release"
  jaq -r '.release_id' "$release/release.json"
}

build_release() {
  ensure_paths
  local out candidate id final
  if [ -n "$release_override" ]; then
    case $release_override in /*) out=$release_override ;; *) out="$root/$release_override" ;; esac
  else
    candidate="$release_root/candidate.a2"
    rm -rf "$candidate"
    out="$candidate"
  fi
  rm -rf "$out"
  say "building the Tolbana release"
  "$cardinal_bin" release build "$root/content" --out "$out" --players 20 --floors 1 --overlay "$root/mvp/tolbana.kdl"
  "$cardinal_bin" release verify "$out" >/dev/null
  id=$("$cardinal_bin" release inspect "$out" --json | jaq -r '.manifest.release_id')
  if [ -z "$release_override" ]; then
    mkdir -p "$release_root/releases"
    final="$release_root/releases/$id"
    if [ -d "$final" ]; then
      "$cardinal_bin" release verify "$final" >/dev/null || die "the retained release $final does not verify"
      rm -rf "$candidate"
    else
      mv "$candidate" "$final"
    fi
    printf '%s\n' "$final" >"$release_current"
    release="$final"
  else
    release="$out"
  fi
  say "release $id $release"
}

db_up() {
  have docker || die "docker is required for the MVP PostgreSQL realm"
  docker compose -f "$compose" up -d >/dev/null
  local tries=0
  until docker compose -f "$compose" exec -T postgres pg_isready -U aincrad -d aincrad >/dev/null 2>&1; do
    tries=$((tries + 1))
    [ "$tries" -lt 60 ] || die "PostgreSQL did not become ready on 127.0.0.1:55433"
    sleep 1
  done
}

realm_exists() {
  [ -x "$server_bin" ] && "$server_bin" health "$db" "$realm" >/dev/null 2>&1
}

roster_json() {
  "$server_bin" roster "$db" "$realm"
}

profile_status() {
  curl --max-time 3 -sS -o "$state/profile.json" -w '%{http_code}' "$profile_url" 2>/dev/null || true
}

server_alive() {
  [ -f "$server_pid" ] && kill -0 "$(cat "$server_pid")" 2>/dev/null
}

gateway_alive() {
  [ -f "$gateway_pid" ] && kill -0 "$(cat "$gateway_pid")" 2>/dev/null
}

wait_ready() {
  local tries=0
  until grep -q '"ready":true' "$server_log" 2>/dev/null; do
    tries=$((tries + 1))
    if ! server_alive; then
      tail -20 "$server_log" >&2 2>/dev/null || true
      die "a2-server exited before it was ready"
    fi
    [ "$tries" -lt 60 ] || die "a2-server did not become ready"
    sleep 1
  done
}

start_server() {
  ensure_paths
  if server_alive; then return; fi
  rm -f "$server_pid" "$feeder_pid" "$socket"
  : >"$server_log"
  [ -f "$commands" ] || : >"$commands"
  rm -f "$state/server.in"
  mkfifo "$state/server.in"
  tail -n 0 -f "$commands" </dev/null >"$state/server.in" 2>>"$server_log" &
  echo $! >"$feeder_pid"
  "$server_bin" serve "$db" "$realm" "$lag_ms" "$socket" <"$state/server.in" >>"$server_log" 2>&1 &
  echo $! >"$server_pid"
  wait_ready
}

stop_pid() {
  local file=$1 expected=$2
  [ -f "$file" ] || return 0
  local pid command
  pid=$(cat "$file")
  command=$(ps -p "$pid" -o command= 2>/dev/null || true)
  case "$command" in
    *"$expected"*) ;;
    *) rm -f "$file"; return 0 ;;
  esac
  if kill -0 "$pid" 2>/dev/null; then
    kill "$pid" 2>/dev/null || true
    local tries=0
    while kill -0 "$pid" 2>/dev/null; do
      tries=$((tries + 1))
      [ "$tries" -lt 10 ] || { kill -9 "$pid" 2>/dev/null || true; break; }
      sleep 1
    done
  fi
  rm -f "$file"
}

stop_writer() {
  stop_pid "$server_pid" a2-server
  stop_pid "$feeder_pid" tail
  rm -f "$socket" "$state/server.in"
}

stop_all() {
  stop_writer
  stop_pid "$gateway_pid" a2-gateway
}

gateway_ready() {
  local status
  status=$(curl --max-time 2 -sS -o /dev/null -w '%{http_code}' "$profile_url" 2>/dev/null || true)
  [ "$status" != "000" ] && [ -n "$status" ]
}

start_gateway() {
  if gateway_alive && gateway_ready; then return; fi
  stop_pid "$gateway_pid" a2-gateway
  : >"$gateway_log"
  [ -S "$socket" ] || die "writer socket is missing; start the server first"
  "$gateway_bin" "$socket" "127.0.0.1:$gateway_port" >>"$gateway_log" 2>&1 &
  echo $! >"$gateway_pid"
  local tries=0
  until gateway_ready; do
    tries=$((tries + 1))
    if ! gateway_alive; then
      tail -20 "$gateway_log" >&2 2>/dev/null || true
      die "a2-gateway exited before it was ready"
    fi
    [ "$tries" -lt 30 ] || die "a2-gateway did not become ready on $gateway_url"
    sleep 1
  done
}

claim_actor() {
  roster_json | jaq -r 'select(.players) | .players[] | select(.name == "Kirito") | .id'
}

claim_if_needed() {
  local status
  status=$(profile_status)
  case "$status" in
    200)
      if [ "$(jaq -r '.result.ok.profile.active // false' "$state/profile.json")" != true ]; then
        die "profile $profile exists but does not hold an active control; run make mvp-reset"
      fi
      return
      ;;
    404) ;;
    *) die "gateway profile read failed with HTTP $status" ;;
  esac
  local actor
  actor=$(claim_actor)
  [ -n "$actor" ] || die "the release has no Kirito to claim"
  say "claiming $profile as actor $actor"
  printf 'claim %s %s\n' "$profile" "$actor" >>"$commands"
  local tries=0
  until [ "$(profile_status)" = 200 ] && [ "$(jaq -r '.result.ok.profile.active // false' "$state/profile.json")" = true ]; do
    tries=$((tries + 1))
    [ "$tries" -lt 30 ] || die "profile $profile did not become active"
    sleep 1
  done
}

profile_ready() {
  local who=$1
  curl --max-time 3 -sS "$gateway_url/v1/realms/$realm/profiles/$who" 2>/dev/null | jaq -e '.result.ok.profile.active == true' >/dev/null 2>&1
}

claim_peer() {
  local who=${1:-$peer_profile}
  local actor=${2:-}
  [ -n "$who" ] || die "usage: realm.sh claim <profile> [actor]"
  [ "$who" != "$profile" ] || die "profile $who is the primary profile"
  require_realm
  if profile_ready "$who"; then
    say "profile $who already holds an actor"
    return
  fi
  if [ -z "$actor" ]; then
    actor=$(curl --max-time 5 -sS "$profile_url/observation" 2>/dev/null | jaq -r '[(.result.ok.observation.observation.scene.actors // [])[] | select(.motion == null)] | sort_by(.actor) | .[0].actor // empty')
  fi
  if [ -z "$actor" ] || [ "$actor" = null ]; then
    actor=$(roster_json | jaq -r '.players[] | select(.controller == "heuristic" and .location_name == "Tolbana") | .id' | head -1)
  fi
  [ -n "$actor" ] || die "no resident of Tolbana is free to claim"
  say "claiming $who as actor $actor"
  printf 'claim %s %s\n' "$who" "$actor" >>"$commands"
  local tries=0
  until profile_ready "$who"; do
    tries=$((tries + 1))
    [ "$tries" -lt 30 ] || die "profile $who did not become active"
    sleep 1
  done
}

join_profile() {
  local who=${1:-$peer_profile}
  [ -n "$who" ] || die "usage: realm.sh join [profile]"
  [ "$who" != "$profile" ] || die "profile $who is the primary profile"
  require_realm
  if profile_ready "$who"; then
    say "profile $who already holds an actor"
    return
  fi
  local protocol request_id body
  protocol=$(curl --max-time 5 -sS "$profile_url/observation" 2>/dev/null | jaq -r '.result.ok.observation.observation.protocol')
  [ -n "$protocol" ] && [ "$protocol" != null ] || die "no protocol version from the primary profile"
  request_id="join-$(date +%s)-$$"
  body=$(curl --max-time 15 -sS -X POST "$gateway_url/v1/realms/$realm/profiles/$who/join" \
    -H "Content-Type: application/json" \
    -H "Idempotency-Key: $request_id" \
    --data "{\"protocol\":$protocol}")
  printf '%s' "$body" | jaq -e '.result.ok.join.receipt.admitted' >/dev/null || die "join refused: $body"
  local actor
  actor=$(printf '%s' "$body" | jaq -r '.result.ok.join.receipt.admitted.identity.actor')
  say "joined $who as actor $actor"
}

restart() {
  require_realm
  stop_writer
  start_server
  start_gateway
  claim_if_needed
  status
}

require_realm() {
  resolve_release
  realm_exists || die "realm $realm does not exist; run make mvp-setup"
  local expected actual
  expected=$(release_id)
  actual=$(roster_json | jaq -r '.release')
  [ "$expected" = "$actual" ] || die "realm $realm runs release $actual, but $release is $expected; run make mvp-reset, then make mvp-setup"
}

setup() {
  build_tools
  db_up
  "$server_bin" migrate "$db"
  resolve_release
  if [ -z "$release" ] || [ ! -f "$release/release.json" ]; then
    build_release
  else
    verify_release
  fi
  if realm_exists; then
    require_realm
  else
    say "initializing realm $realm at seed $seed"
    "$server_bin" init "$db" "$realm" "$release" "$seed"
    # The claimed actor must not spend the opening minutes on a heuristic errand
    # before the human arrives: bind the profile at the first instant.
    local claimed
    claimed=$(claim_actor)
    say "binding $profile to actor $claimed before its first decision"
    "$server_bin" claim "$db" "$realm" "$profile" "$claimed" >/dev/null
  fi
  start_server
  start_gateway
  claim_if_needed
  status
}

verify_release() {
  resolve_release
  [ -f "$release/release.json" ] || die "the release at $release is missing; run make mvp-release"
  "$cardinal_bin" release verify "$release" >/dev/null || die "the release at $release does not verify"
}

dev() {
  require_realm
  start_server
  start_gateway
  claim_if_needed
  status
  say "client: make mvp-client (Vite on 127.0.0.1:5173)"
}

scene() {
  build_cardinal
  resolve_release
  [ -n "$release" ] && [ -f "$release/release.json" ] || die "no MVP release; run make mvp-release"
  "$cardinal_bin" release verify "$release" >/dev/null || die "the release at $release does not verify"
  "$cardinal_bin" scene export "$release" --out "$catalog"
}

status() {
  local roster
  roster=$(roster_json)
  printf '%s\n' "$roster" | jaq -r '"realm \(.realm)  release \(.release)  position \(.position)  actors \(.players | length)\nexternal " + ([.players[] | select(.controller == "external") | "\(.id) \(.name)"] | if length == 0 then "none" else join(", ") end) + "  tolbanan actors \(.players | map(select(.location_name == "Tolbana")) | length)\nheuristic actors \(.players | map(select(.controller == "heuristic")) | length)"'
}

smoke() {
  ensure_paths
  build_cardinal
  dev >/dev/null
  local before after actor status_code
  mkdir -p "$state/smoke"
  before=$(roster_json)
  printf '%s\n' "$before" >"$state/smoke/roster.json"
  printf '%s' "$before" | jaq -e '.players | length == 20' >/dev/null || die "the realm does not hold exactly 20 actors"
  printf '%s' "$before" | jaq -e '[.players[].name] | unique | length == 20' >/dev/null || die "actor names are not unique"
  printf '%s' "$before" | jaq -e '[.players[].id] | unique | length == 20' >/dev/null || die "actor ids are not unique"
  printf '%s' "$before" | jaq -e '[.players[] | select(.controller == "heuristic")] | length == 19' >/dev/null || die "nineteen autonomous actors were expected"
  printf '%s' "$before" | jaq -e '[.players[] | select(.controller == "heuristic") | select(.activity != null)] | length > 0' >/dev/null || die "no autonomous actor has made a decision"
  printf '%s' "$before" | jaq -e '[.players[] | select(.controller == "external")] | length == 1' >/dev/null || die "one claimed actor was expected"
  actor=$(printf '%s' "$before" | jaq -r '.players[] | select(.controller == "external") | .id')
  printf '%s' "$before" | jaq -e --argjson actor "$actor" '.players[] | select(.id == $actor) | .location_name == "Tolbana"' >/dev/null || die "the claimed actor is not in Tolbana"
  printf '%s' "$before" | jaq -e --argjson actor "$actor" '.players[] | select(.id == $actor) | .alive == true' >/dev/null || die "the claimed actor is dead"

  status_code=$(profile_status)
  [ "$status_code" = 200 ] || die "profile read failed with HTTP $status_code"
  cp "$state/profile.json" "$state/smoke/profile.json"
  jaq -e --argjson actor "$actor" '.result.ok.profile.active == true and .result.ok.profile.identity.actor == $actor' "$state/smoke/profile.json" >/dev/null || die "profile does not own the claimed actor"
  jaq -e --arg release "$(printf '%s' "$before" | jaq -r '.release')" '.result.ok.profile.identity.release == $release' "$state/smoke/profile.json" >/dev/null || die "profile release differs from the realm release"

  status_code=$(curl --max-time 5 -sS -o "$state/smoke/observation.json" -w '%{http_code}' "$profile_url/observation" 2>/dev/null || true)
  [ "$status_code" = 200 ] || die "observation read failed with HTTP $status_code"
  jaq -e '.protocol == .result.ok.observation.observation.protocol' "$state/smoke/observation.json" >/dev/null || die "gateway and observation protocol versions differ"
  jaq -e '.result.ok.observation.now | type == "object"' "$state/smoke/observation.json" >/dev/null || die "observation has no exact simulation instant"
  jaq -e --argjson actor "$actor" '.result.ok.observation.observation.self.id == $actor and .result.ok.observation.observation.self.alive == true' "$state/smoke/observation.json" >/dev/null || die "observation is not the claimed live actor"
  jaq -e --argjson location "$(printf '%s' "$before" | jaq --argjson actor "$actor" -r '.players[] | select(.id == $actor) | .location')" '.result.ok.observation.observation.self.location == $location' "$state/smoke/observation.json" >/dev/null || die "observation location differs from the roster"
  jaq -e '[.result.ok.observation.observation.here.players[].player] as $ids | ($ids | unique | length) == ($ids | length)' "$state/smoke/observation.json" >/dev/null || die "a visible actor is duplicated"
  jaq -e --argjson actor "$actor" '[.result.ok.observation.observation.here.players[].player] | index($actor) == null' "$state/smoke/observation.json" >/dev/null || die "the observer appears among visible actors"
  jaq -e '.result.ok.observation.observation.scene.cursor | type == "object"' "$state/smoke/observation.json" >/dev/null || die "the scene carries no projection cursor"
  jaq -e '[.result.ok.observation.observation.scene.actors[].actor] as $ids | ($ids | unique | length) == ($ids | length)' "$state/smoke/observation.json" >/dev/null || die "a scene actor is duplicated"
  jaq -e '[.result.ok.observation.observation.scene.actors[].actor] == ([.result.ok.observation.observation.scene.actors[].actor] | sort)' "$state/smoke/observation.json" >/dev/null || die "scene actors are not ordered by id"
  jaq -e --argjson actor "$actor" '.result.ok.observation.observation.scene.actors | all(.actor != $actor)' "$state/smoke/observation.json" >/dev/null || die "the observer is repeated among scene actors"
  jaq -e '[.result.ok.observation.observation.here.players[].player] as $here | [.result.ok.observation.observation.scene.actors[].actor] as $seen | ($seen - $here) | length == 0' "$state/smoke/observation.json" >/dev/null || die "a scene actor is outside the observer's local perception"
  jaq -e '[.result.ok.observation.observation.scene.actors[].appearance.variant] | all(. >= 0 and . < 6)' "$state/smoke/observation.json" >/dev/null || die "a scene actor has an unknown sprite variant"
  jaq -e '[.result.ok.observation.observation.scene.actors[] | "\(.position.x),\(.position.y)"] as $spots | ($spots | unique | length) == ($spots | length)' "$state/smoke/observation.json" >/dev/null || die "two scene actors were given one first tile"
  jaq -e '.result.ok.observation.observation.scene.reach == 3' "$state/smoke/observation.json" >/dev/null || die "the scene does not publish its reach"
  jaq -e '[.result.ok.observation.observation.scene.actors[] | select((.name | length) == 0)] | length == 0' "$state/smoke/observation.json" >/dev/null || die "a perceived actor has no name"
  jaq -e 'any(.result.ok.observation.observation.scene.actors[]; any(.social[]; .kind == "tell"))' "$state/smoke/observation.json" >/dev/null || die "the scene offers no supported social action"
  jaq -e '.result.ok.observation.observation.here.vendors | length > 0' "$state/smoke/observation.json" >/dev/null || die "the general vendor is missing from the observation"

  local realm_release actor_location catalog_digest server_digest
  realm_release=$(printf '%s' "$before" | jaq -r '.release')
  actor_location=$(printf '%s' "$before" | jaq --argjson actor "$actor" -r '.players[] | select(.id == $actor) | .location')
  "$cardinal_bin" scene export "$release" --out "$state/smoke/scene-catalog.json" >/dev/null
  "$server_bin" scene "$db" "$realm" >"$state/smoke/scene.json"
  jaq -e --arg release "$realm_release" '.release == $release and (.scenes | length) > 0' "$state/smoke/scene-catalog.json" >/dev/null || die "the scene catalog does not match the realm release"
  jaq -e --arg release "$realm_release" '.release == $release and (.scenes | length) > 0' "$state/smoke/scene.json" >/dev/null || die "the server scene report does not match the realm release"
  jaq -e 'all(.scenes[]; .reachable and (.targets | length) > 0)' "$state/smoke/scene.json" >/dev/null || die "a scene target is unreachable"
  jaq -e --argjson location "$actor_location" 'any(.scenes[]; .location == $location)' "$state/smoke/scene-catalog.json" >/dev/null || die "the claimed actor's location has no compiled scene"
  catalog_digest=$(jaq -r '.scenes[0].map_digest' "$state/smoke/scene-catalog.json")
  server_digest=$(jaq -r '.scenes[0].scene.map_digest' "$state/smoke/scene.json")
  [ "$catalog_digest" = "$server_digest" ] || die "the client catalog and the server report disagree on the map digest"
  jaq -e '(.items | length) > 0 and (.vendors | length) > 0' "$state/smoke/scene-catalog.json" >/dev/null || die "the scene catalog carries no item or vendor index"
  jaq -e 'any(.scenes[]; any(.anchors[]; .kind == "vendor" and .target_id != null))' "$state/smoke/scene-catalog.json" >/dev/null || die "no vendor anchor names its vendor id"

  local protocol generation move_scene move_now move_target move_expected move_request move_state submit_code position readers
  protocol=$(jaq -r '.protocol' "$state/smoke/observation.json")
  generation=$(jaq -r '.result.ok.profile.identity.generation' "$state/smoke/profile.json")
  move_scene=$(jaq -r '.result.ok.observation.observation.scene.scene' "$state/smoke/observation.json")
  move_now=$(jaq -c '.result.ok.observation.now' "$state/smoke/observation.json")
  set -- $(jaq -r '.result.ok.observation.observation.scene.self.position | "\(.x) \(.y)"' "$state/smoke/observation.json")
  if [ "$1" = 24 ] && [ "$2" = 26 ]; then set -- 24 29; else set -- 24 26; fi
  move_target=$(jaq -nc --argjson x "$1" --argjson y "$2" '{x:$x,y:$y}')
  move_expected=$(printf '%s' "$move_target" | jaq -r '"\(.x),\(.y)"')
  jaq -n --argjson protocol "$protocol" --argjson actor "$actor" --argjson generation "$generation" --argjson now "$move_now" --argjson scene "$move_scene" --argjson to "$move_target" '{protocol:$protocol,command:{actor:$actor,generation:$generation,not_before:$now,expires:null,intent:{move:{scene:$scene,to:$to}}}}' >"$state/smoke/move-command.json"
  move_request="mvp-smoke-move-$(date +%s)-$$"
  submit_code=$(curl --max-time 5 -sS -o "$state/smoke/move-submit.json" -w '%{http_code}' -X POST -H 'Content-Type: application/json' -H "Idempotency-Key: $move_request" --data @"$state/smoke/move-command.json" "$profile_url/commands" 2>/dev/null || true)
  [ "$submit_code" = 200 ] || die "the move command was not admitted (HTTP $submit_code)"
  move_state=""
  for _ in $(seq 1 100); do
    curl --max-time 5 -sS -o "$state/smoke/move-receipt.json" "$profile_url/commands/$move_request" 2>/dev/null || true
    move_state=$(jaq -r '.result.ok.receipt.receipt.state // empty' "$state/smoke/move-receipt.json" 2>/dev/null || true)
    [ "$move_state" = applied ] && break
    [ "$move_state" = rejected ] && die "the move was refused: $(jaq -r '.result.ok.receipt.receipt.reason // "no reason"' "$state/smoke/move-receipt.json")"
    sleep 0.1
  done
  [ "$move_state" = applied ] || die "the move receipt did not become applied (last state: ${move_state:-none})"
  position=""
  for _ in $(seq 1 100); do
    curl --max-time 5 -sS -o "$state/smoke/observation-moved.json" "$profile_url/observation" 2>/dev/null || true
    position=$(jaq -r '.result.ok.observation.observation.scene.self.position | "\(.x),\(.y)"' "$state/smoke/observation-moved.json" 2>/dev/null || true)
    [ "$position" = "$move_expected" ] && break
    sleep 0.1
  done
  [ "$position" = "$move_expected" ] || die "the actor did not arrive at $move_expected (at ${position:-none})"
  curl --max-time 5 -sS -o "$state/smoke/observation-reader-a.json" "$profile_url/observation" 2>/dev/null || true
  curl --max-time 5 -sS -o "$state/smoke/observation-reader-b.json" "$profile_url/observation" 2>/dev/null || true
  readers=$(jaq -r '.result.ok.observation.observation.scene.self.position | "\(.x),\(.y)"' "$state/smoke/observation-reader-a.json")
  [ "$readers" = "$(jaq -r '.result.ok.observation.observation.scene.self.position | "\(.x),\(.y)"' "$state/smoke/observation-reader-b.json")" ] || die "two readers disagree about the actor's tile"
  [ "$readers" = "$move_expected" ] || die "a reader sees the actor at $readers, not $move_expected"
  jaq -e --argjson actor "$actor" '.result.ok.observation.observation.scene.self.actor == $actor' "$state/smoke/observation-reader-a.json" >/dev/null || die "the scene does not name the claimed actor"

  move_request="mvp-smoke-move-rejected-$(date +%s)-$$"
  jaq -n --argjson protocol "$protocol" --argjson actor "$actor" --argjson generation "$generation" --argjson now "$move_now" --argjson scene "$move_scene" '{protocol:$protocol,command:{actor:$actor,generation:$generation,not_before:$now,expires:null,intent:{move:{scene:$scene,to:{x:0,y:0}}}}}' >"$state/smoke/move-refused-command.json"
  submit_code=$(curl --max-time 5 -sS -o "$state/smoke/move-refused-submit.json" -w '%{http_code}' -X POST -H 'Content-Type: application/json' -H "Idempotency-Key: $move_request" --data @"$state/smoke/move-refused-command.json" "$profile_url/commands" 2>/dev/null || true)
  [ "$submit_code" = 200 ] || die "the refused move was not admitted (HTTP $submit_code)"
  move_state=""
  for _ in $(seq 1 100); do
    curl --max-time 5 -sS -o "$state/smoke/move-refused-receipt.json" "$profile_url/commands/$move_request" 2>/dev/null || true
    move_state=$(jaq -r '.result.ok.receipt.receipt.state // empty' "$state/smoke/move-refused-receipt.json" 2>/dev/null || true)
    [ "$move_state" = rejected ] && break
    sleep 0.1
  done
  [ "$move_state" = rejected ] || die "a blocked tile was not refused as a receipt outcome (last state: ${move_state:-none})"
  jaq -e '.result.ok.receipt.receipt.reason | type == "string" and length > 0' "$state/smoke/move-refused-receipt.json" >/dev/null || die "the refused move carries no reason"
  printf 'checkpoint\n' >>"$commands"
  sleep 1
  "$server_bin" health "$db" "$realm" >"$state/smoke/health-before.json"
  stop_writer
  start_server
  after=$("$server_bin" health "$db" "$realm")
  printf '%s\n' "$after" >"$state/smoke/health-after.json"
  printf '%s' "$after" | jaq -e '.mode == "running"' >/dev/null || die "recovered realm is not running"
  local before_position after_position
  before_position=$(jaq -r '.position | tonumber' "$state/smoke/health-before.json")
  after_position=$(printf '%s' "$after" | jaq -r '.position | tonumber')
  [ "$after_position" -ge "$before_position" ] || die "recovered position went backwards"
  start_gateway
  claim_if_needed
  after=$(roster_json)
  printf '%s\n' "$after" | jaq -e '.players | length == 20' >/dev/null || die "the recovered realm does not hold exactly 20 actors"
  printf '%s\n' "$after" | jaq -e '[.players[] | select(.controller == "external")] | length == 1' >/dev/null || die "the recovered realm lost or gained the claim"
  printf '%s\n' "$after" >"$state/smoke/roster-recovered.json"
  curl --max-time 5 -sS -o "$state/smoke/observation-restored.json" "$profile_url/observation" 2>/dev/null || true
  position=$(jaq -r '.result.ok.observation.observation.scene.self.position | "\(.x),\(.y)"' "$state/smoke/observation-restored.json" 2>/dev/null || true)
  [ "$position" = "$move_expected" ] || die "the restarted realm restored tile ${position:-none}, not $move_expected"

  say "mvp-smoke: ok  realm=$realm release=$(printf '%s' "$after" | jaq -r '.release') actor=$actor position=$after_position tolbanan-actors=$(printf '%s' "$after" | jaq '[.players[] | select(.location_name == "Tolbana")] | length') scene-actors=$(jaq -r '.result.ok.observation.observation.scene.actors | length' "$state/smoke/observation.json")"
  say "artifacts: $state/smoke"
}

reset() {
  stop_all
  if have docker; then
    docker compose -f "$compose" down -v --remove-orphans >/dev/null 2>&1 || true
  fi
  rm -rf "$state"
  say "removed the $realm realm and its database volume; the releases under $release_root/releases are kept"
}

case "${1:-}" in
  release) build_cardinal; build_release ;;
  setup) setup ;;
  dev) dev ;;
  scene) scene ;;
  smoke) smoke ;;
  reset) reset ;;
  claim) claim_peer "${2:-}" "${3:-}" ;;
  join) join_profile "${2:-}" ;;
  restart) restart ;;
  roster) require_realm; status ;;
  roster-json) require_realm; roster_json ;;
  help|--help|-h|'') say "usage: scripts/mvp/realm.sh <release|setup|dev|scene|smoke|reset|claim|join|restart|roster|roster-json>" ;;
  *) die "unknown command $1; use release, setup, dev, scene, smoke, reset or roster" ;;
esac
