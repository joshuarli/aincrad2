#!/usr/bin/env bash
set -euo pipefail

script_dir="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
git_common_dir="$(git -C "$script_dir" rev-parse --path-format=absolute --git-common-dir)"
repo_root="$(dirname "$git_common_dir")"
container_name="${AINCRAD_PG_CONTAINER:-sdk-server-baseline}"
if [[ "$container_name" =~ ^sdk-server-baseline(-[A-Za-z0-9][A-Za-z0-9_.-]*)?$ ]]; then
  state_suffix="${container_name#sdk-server-baseline}"
else
  printf '%s\n' "AINCRAD_PG_CONTAINER must be sdk-server-baseline or a sdk-server-baseline-* name" >&2
  exit 1
fi
state_dir="$repo_root/.work/tmp/sdk-server/baseline$state_suffix"
ownership_label=org.aincrad.sdk-server.baseline
action="${1:-}"

fail() {
  printf '%s\n' "$1" >&2
  exit 1
}

container_exists() {
  docker container inspect "$container_name" >/dev/null 2>&1
}

require_owned_container() {
  local owner
  owner="$(docker inspect --format "{{ index .Config.Labels \"$ownership_label\" }}" "$container_name")"
  [[ "$owner" == "$container_name" ]] || fail "container $container_name is not owned by this fixture"
}

create_container() {
  docker run --detach \
    --name "$container_name" \
    --label "$ownership_label=$container_name" \
    --publish 127.0.0.1::5432 \
    --volume "$state_dir/pgdata:/var/lib/postgresql" \
    --env POSTGRES_USER=aincrad \
    --env POSTGRES_HOST_AUTH_METHOD=trust \
    --env POSTGRES_DB=aincrad \
    postgres:18 >/dev/null
}

reset_fixture_data() {
  docker run --rm --user 0 \
    --volume "$state_dir/pgdata:/probe" \
    --entrypoint /bin/sh postgres:18 \
    -ec 'find /probe -mindepth 1 -maxdepth 1 -exec rm -rf -- {} +'
}

fixture_has_pg_version() {
  docker run --rm --user 0 \
    --volume "$state_dir/pgdata:/probe:ro" \
    --entrypoint /bin/sh postgres:18 \
    -ec 'test -n "$(find /probe -maxdepth 5 -type f -name PG_VERSION -print -quit)"'
}

connection_details() {
  local published port
  published="$(docker port "$container_name" 5432/tcp)"
  port="${published##*:}"
  printf 'A2_SERVER_TEST_DATABASE=postgres://aincrad@127.0.0.1:%s/aincrad\n' "$port"
  printf 'A2_SERVER_TEST_RELEASE=%s/release\n' "$state_dir"
}

case "$action" in
  start)
    [[ $# == 1 ]] || fail "usage: $0 start|status|stop|destroy"
    mkdir -p "$state_dir/pgdata"
    if container_exists; then
      require_owned_container
      mounted_source="$(docker inspect --format '{{range .Mounts}}{{if eq .Destination "/var/lib/postgresql"}}{{.Source}}{{end}}{{end}}' "$container_name")"
      [[ "$mounted_source" == "$state_dir/pgdata" ]] || fail "owned container $container_name uses bind path $mounted_source, expected $state_dir/pgdata; run $script_dir/pg-baseline.sh destroy and retry"
      if ! fixture_has_pg_version; then
        docker rm --force "$container_name" >/dev/null
        reset_fixture_data
        create_container
      elif [[ "$(docker inspect --format '{{.State.Running}}' "$container_name")" != true ]]; then
        docker start "$container_name" >/dev/null
      fi
    else
      create_container
    fi
    ready=false
    for ((attempt = 0; attempt < 60; attempt += 1)); do
      if docker exec "$container_name" pg_isready -U aincrad -d aincrad >/dev/null 2>&1; then
        ready=true
        break
      fi
      sleep 1
    done
    [[ "$ready" == true ]] || {
      docker logs "$container_name" >&2
      fail "PostgreSQL did not become ready within 60 seconds"
    }
    if ! fixture_has_pg_version; then
      fail "PostgreSQL is ready but its owned bind path has no PG_VERSION; inspect $state_dir/pgdata, run $script_dir/pg-baseline.sh destroy, and retry"
    fi
    connection_details
    ;;
  status)
    [[ $# == 1 ]] || fail "usage: $0 start|status|stop|destroy"
    container_exists || fail "container $container_name does not exist"
    require_owned_container
    docker inspect --format '{{.State.Status}}' "$container_name"
    connection_details
    ;;
  stop)
    [[ $# == 1 ]] || fail "usage: $0 start|status|stop|destroy"
    if container_exists; then
      require_owned_container
      docker rm --force "$container_name" >/dev/null
    fi
    ;;
  destroy)
    [[ $# == 1 ]] || fail "usage: $0 start|status|stop|destroy"
    if container_exists; then
      require_owned_container
      docker rm --force "$container_name" >/dev/null
    fi
    rm -rf "$state_dir"
    ;;
  *)
    fail "usage: $0 start|status|stop|destroy"
    ;;
esac
