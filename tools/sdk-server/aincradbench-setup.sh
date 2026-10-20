#!/usr/bin/env bash
set -euo pipefail

script_dir="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
repo_root="$(git -C "$script_dir" rev-parse --show-toplevel)"
git_common_dir="$(git -C "$repo_root" rev-parse --path-format=absolute --git-common-dir)"
work_root="$(dirname "$git_common_dir")/.work"
output_root="$work_root/tmp/sdk-server/aincradbench"
target_root="$work_root/target/sdk-server-aincradbench"

fail() {
  printf '%s\n' "$1" >&2
  exit 1
}

resolve_work_path() {
  python3 - "$work_root" "$1" <<'PY'
import pathlib
import sys

root = pathlib.Path(sys.argv[1]).resolve(strict=True)
path = pathlib.Path(sys.argv[2]).resolve()
try:
    path.relative_to(root)
except ValueError:
    raise SystemExit(f"path must remain under {root}: {path}")
print(path)
PY
}

while (($#)); do
  case "$1" in
    --output)
      (($# >= 2)) || fail "--output requires a path"
      output_root="$2"
      shift 2
      ;;
    --target-dir)
      (($# >= 2)) || fail "--target-dir requires a path"
      target_root="$2"
      shift 2
      ;;
    -h|--help)
      printf 'usage: %s [--output .work/tmp/sdk-server/aincradbench] [--target-dir .work/target/sdk-server-aincradbench]\n' "$0"
      exit 0
      ;;
    *)
      fail "unknown argument: $1"
      ;;
  esac
done

exclude_file="$git_common_dir/info/exclude"

mkdir -p "$(dirname "$exclude_file")"
if ! grep -qxF '/.work/' "$exclude_file" 2>/dev/null; then
  printf '/.work/\n' >> "$exclude_file"
fi
mkdir -p "$work_root"
output_root="$(resolve_work_path "$output_root")"
target_root="$(resolve_work_path "$target_root")"
tmp_root="$output_root/tmp"
tools_root="$work_root/tools"
bun_root="$tools_root/bun/bun-linux-x64-musl"
harbor_root="$tools_root/harbor"
docker_config="$tools_root/docker-config"
compose_version="v5.6.0"
sdk_root="$output_root/sdk"
release_root="$output_root/releases"
candidate_release="$output_root/release-candidate"
cargo_home="${CARGO_HOME:-${HOME:?HOME must be set}/.cargo}"
cargo_bin="${CARGO_BIN_DIR:-$cargo_home/bin}"
rustc_wrapper="${RUSTC_WRAPPER:-$cargo_bin/kache}"

mkdir -p "$work_root" "$tmp_root" "$target_root" "$tools_root" "$release_root" "$docker_config"
mkdir -p "$output_root/jobs"
export TMPDIR="$tmp_root"
export UV_CACHE_DIR="$tools_root/uv-cache"
export UV_PROJECT_ENVIRONMENT="$harbor_root"
export BUN_INSTALL_CACHE_DIR="$tools_root/bun/cache"
export CARGO_TARGET_DIR="$target_root"
export DOCKER_CONFIG="$docker_config"
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-2}"
export RUSTC_WRAPPER="$rustc_wrapper"
export PATH="$cargo_bin:$bun_root:$harbor_root/bin:$PATH"
pg_container="${AINCRAD_PG_CONTAINER:-sdk-server-baseline}"
export AINCRAD_PG_CONTAINER="$pg_container"

[[ "$(uname -s)" == Linux && "$(uname -m)" == x86_64 ]] || fail "AincradBench task images require Linux x86_64 binaries; run setup on a Linux x86_64 host"
[[ -x "$RUSTC_WRAPPER" ]] || fail "install kache at $rustc_wrapper and retry"
command -v cargo >/dev/null || fail "install the pinned Rust toolchain with rustup"
command -v jaq >/dev/null || fail "install jaq to read the pinned Bun version from package.json"
command -v python3 >/dev/null || fail "install Python 3.12 or newer"
command -v uv >/dev/null || fail "install uv to provision Harbor from uv.lock"
command -v curl >/dev/null || fail "install curl to provision Bun 1.4.3"
command -v unzip >/dev/null || fail "install unzip to provision Bun 1.4.3"
command -v docker >/dev/null || fail "install Docker to provision the disposable PostgreSQL fixture"
docker info >/dev/null 2>&1 || fail "start Docker before provisioning the disposable PostgreSQL fixture"
compose_plugin="$docker_config/cli-plugins/docker-compose"
if [[ ! -x "$compose_plugin" ]] || [[ "$(DOCKER_CONFIG="$docker_config" docker compose version 2>/dev/null || true)" != "Docker Compose version $compose_version" ]]; then
  compose_archive="$tmp_root/docker-compose-${compose_version}-linux-x86_64"
  mkdir -p "$(dirname "$compose_plugin")"
  curl --fail --location --silent --show-error \
    "https://github.com/docker/compose/releases/download/${compose_version}/docker-compose-linux-x86_64" \
    --output "$compose_archive"
  install -m 0755 "$compose_archive" "$compose_plugin"
fi
[[ "$(docker compose version 2>/dev/null || true)" == "Docker Compose version $compose_version" ]] || fail "install Docker Compose $compose_version under $compose_plugin"
if [[ ${AINCRAD_OPENCODE2+x} ]]; then
  opencode2="$AINCRAD_OPENCODE2"
else
  opencode2="$(command -v opencode2 || true)"
fi

rustc_host="$(rustc -vV | sed -n 's/^host: //p')"
[[ "$rustc_host" == x86_64-unknown-linux-musl ]] || fail "the task image currently requires the pinned x86_64-unknown-linux-musl Rust toolchain; found $rustc_host"
if [[ -n "$opencode2" ]]; then
  [[ -x "$opencode2" ]] || fail "AINCRAD_OPENCODE2 must be an executable Linux x86_64 musl CLI"
  command -v file >/dev/null || fail "install file to validate the optional OpenCode CLI"
  command -v ldd >/dev/null || fail "install ldd to validate the optional OpenCode musl runtime"
  opencode_description="$(file -L "$opencode2")"
  [[ "$opencode_description" == *"ELF 64-bit"* && "$opencode_description" == *"x86-64"* ]] || fail "AINCRAD_OPENCODE2 must be a Linux x86_64 executable"
  opencode_dependencies="$(ldd "$opencode2" 2>&1 || true)"
  [[ "$opencode_dependencies" == *"ld-musl-x86_64.so.1"* ]] || fail "AINCRAD_OPENCODE2 must use the x86_64 musl runtime required by task images"
  "$opencode2" --version >&2
fi
bun_version="$(jaq -r '.packageManager | select(startswith("bun@")) | split("@")[1]' "$repo_root/benchmarks/aincrad/package.json")"
sdk_bun_version="$(jaq -r '.packageManager | select(startswith("bun@")) | split("@")[1]' "$repo_root/packages/sdk/package.json")"
[[ -n "$bun_version" && "$bun_version" == "$sdk_bun_version" ]] || fail "benchmark and SDK packageManager pins must identify the same Bun version"
harbor_version="$(python3 - "$repo_root/benchmarks/aincrad/pyproject.toml" <<'PY'
import pathlib
import sys
import tomllib

project = tomllib.loads(pathlib.Path(sys.argv[1]).read_text())
pins = [
    dependency.removeprefix("harbor==")
    for dependency in project["project"]["optional-dependencies"]["dev"]
    if dependency.startswith("harbor==")
]
if len(pins) != 1:
    raise SystemExit("pyproject.toml must pin exactly one Harbor version")
print(pins[0])
PY
)"

for dependency in h12tiny hyper-futures-lite h2-futures-lite; do
  dependency_root="$(dirname "$repo_root")/$dependency"
  [[ -f "$dependency_root/Cargo.toml" ]] || fail "missing $dependency_root; check out $dependency beside aincrad2"
done

task_bun="$bun_root/bun"
if [[ ! -x "$task_bun" ]] || [[ "$("$task_bun" --version)" != "$bun_version" ]]; then
  bun_archive="$tmp_root/bun-v${bun_version}-linux-x64-musl.zip"
  bun_stage="$tmp_root/bun-install"
  rm -rf "$bun_stage"
  mkdir -p "$bun_stage"
  curl --fail --location --silent --show-error \
    "https://github.com/oven-sh/bun/releases/download/bun-v${bun_version}/bun-linux-x64-musl.zip" \
    --output "$bun_archive"
  unzip -q "$bun_archive" -d "$bun_stage"
  [[ -x "$bun_stage/bun-linux-x64-musl/bun" ]] || fail "Bun archive did not contain bun-linux-x64-musl/bun"
  mkdir -p "$bun_root"
  install -m 0755 "$bun_stage/bun-linux-x64-musl/bun" "$task_bun"
fi
[[ "$("$task_bun" --version)" == "$bun_version" ]] || fail "the staged Linux Bun must match the packageManager pin"
host_bun="$task_bun"

uv sync --locked --extra dev --project "$repo_root/benchmarks/aincrad" >&2
harbor="$harbor_root/bin/harbor"
[[ -x "$harbor" ]] || fail "uv did not install Harbor at $harbor"
[[ "$("$harbor" --version)" == "$harbor_version" ]] || fail "Harbor must match pyproject.toml's pinned version"

mkdir -p "$sdk_root"
rm -rf "$sdk_root/src" "$sdk_root/tests" "$sdk_root/examples"
cp -a "$repo_root/packages/sdk/package.json" "$repo_root/packages/sdk/bun.lock" "$repo_root/packages/sdk/tsconfig.json" "$sdk_root/"
cp -a "$repo_root/packages/sdk/src" "$repo_root/packages/sdk/tests" "$repo_root/packages/sdk/examples" "$sdk_root/"
(
  cd "$sdk_root"
  "$host_bun" install --frozen-lockfile >&2
  "$host_bun" --bun run typecheck >&2
)

"$script_dir/pg-baseline.sh" start >&2
pg_port="$(docker port "$pg_container" 5432/tcp | sed 's/.*://')"
if [[ "$(docker exec "$pg_container" psql -U aincrad -d postgres -tAc "SELECT 1 FROM pg_database WHERE datname = 'aincradbench'")" != 1 ]]; then
  docker exec "$pg_container" createdb -U aincrad aincradbench
fi
if [[ "$(docker exec "$pg_container" psql -U aincrad -d postgres -tAc "SELECT 1 FROM pg_database WHERE datname = 'aincraddemo'")" != 1 ]]; then
  docker exec "$pg_container" createdb -U aincrad aincraddemo
fi
database_url="postgres://aincrad@127.0.0.1:$pg_port/aincradbench"
demo_database_url="postgres://aincrad@127.0.0.1:$pg_port/aincraddemo"

(
  cd "$repo_root"
  cargo build --locked --profile iteration \
    --package a2-cardinal \
    --package a2-server \
    --package a2-gateway \
    --package a2-worldlab >&2
)

cardinal="$target_root/iteration/a2-cardinal"
worldlab="$target_root/iteration/worldlab"
server="$target_root/iteration/a2-server"
gateway="$target_root/iteration/a2-gateway"
fixture_checker="$target_root/iteration/aincrad-fixtures"
fixture_prepare="$target_root/iteration/aincrad-fixture-prepare"
for executable in "$cardinal" "$worldlab" "$server" "$gateway"; do
  [[ -x "$executable" ]] || fail "Cargo did not produce $executable"
done

(
  cd "$repo_root"
  cargo build --locked --manifest-path benchmarks/aincrad/fixtures/Cargo.toml \
    --profile iteration --target-dir "$target_root" >&2
)
for executable in "$fixture_checker" "$fixture_prepare"; do
  [[ -x "$executable" ]] || fail "Cargo did not produce $executable"
done

rm -rf "$candidate_release"
"$cardinal" release build content --out "$candidate_release" >&2
release_id="$("$cardinal" release verify "$candidate_release" | sed -n 's/^verified release //p')"
[[ "$release_id" =~ ^[0-9a-f]{64}$ ]] || fail "cardinal returned an invalid release identity"
release_path="$release_root/$release_id"
if [[ -d "$release_path" ]]; then
  "$cardinal" release verify "$release_path" >/dev/null
  rm -rf "$candidate_release"
else
  mv "$candidate_release" "$release_path"
fi
"$server" migrate "$database_url" >&2
"$server" migrate "$demo_database_url" >&2

rm -rf "$output_root/checkpoints"
for strategy in oracle wrong noop; do
  stage_args=(
    --tasks "$repo_root/benchmarks/aincrad/tasks"
    --sdk "$sdk_root"
    --release "$release_path"
    --release-id "$release_id"
    --worldlab "$worldlab"
    --server "$server"
    --gateway "$gateway"
    --bun "$task_bun"
    --fixture-checker "$fixture_checker"
    --fixture-prepare "$fixture_prepare"
    --reference "$repo_root/benchmarks/aincrad/src/reference.ts"
    --strategies "$repo_root/benchmarks/aincrad/src/strategies.ts"
    --disconnect "$repo_root/benchmarks/aincrad/src/disconnect.ts"
    --checkpoints "$output_root/checkpoints"
    --strategy "$strategy"
    --work-root "$work_root"
    --output "$output_root/stages/$strategy"
  )
  if [[ -n "$opencode2" ]]; then
    stage_args+=(--opencode2 "$opencode2")
  fi
  python3 "$repo_root/benchmarks/aincrad/tools/stage.py" "${stage_args[@]}" >&2
done

harbor="$harbor_root/bin/harbor"
setup_exports="$output_root/setup.env"
setup_exports_temporary="$tmp_root/setup.env.$$"
{
  printf 'export A2_SERVER_TEST_DATABASE=%q\n' "$database_url"
  printf 'export AINCRADBENCH_DEMO_DATABASE=%q\n' "$demo_database_url"
  printf 'export AINCRADBENCH_RELEASE=%q\n' "$release_path"
  printf 'export AINCRADBENCH_RELEASE_ID=%q\n' "$release_id"
  printf 'export AINCRADBENCH_TARGET=%q\n' "$target_root"
  printf 'export AINCRAD_PG_CONTAINER=%q\n' "$pg_container"
  printf 'export DOCKER_CONFIG=%q\n' "$docker_config"
  printf 'export AINCRADBENCH_HARBOR=%q\n' "$harbor"
  printf 'export AINCRADBENCH_BUN=%q\n' "$host_bun"
  printf 'export AINCRADBENCH_JOBS=%q\n' "$output_root/jobs"
  printf 'export AINCRADBENCH_ORACLE_TASKS=%q\n' "$output_root/stages/oracle/harbor/tasks"
  printf 'export AINCRADBENCH_WRONG_TASKS=%q\n' "$output_root/stages/wrong/harbor/tasks"
  printf 'export AINCRADBENCH_NOOP_TASKS=%q\n' "$output_root/stages/noop/harbor/tasks"
} > "$setup_exports_temporary"
mv -f -- "$setup_exports_temporary" "$setup_exports"
cat "$setup_exports"
