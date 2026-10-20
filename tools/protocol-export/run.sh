#!/usr/bin/env bash
set -euo pipefail

worktree_root="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../.." && pwd)"
git_common_dir="$(git -C "$worktree_root" rev-parse --path-format=absolute --git-common-dir)"
repo_root="$(dirname "$git_common_dir")"
work_root="$repo_root/.work"
exclude_file="$(git -C "$repo_root" rev-parse --path-format=absolute --git-path info/exclude)"
if ! awk '
  /^[[:space:]]*#/ { next }
  {
    rule = $0
    gsub(/[[:space:]]/, "", rule)
    if (rule == "/.work/" || rule == ".work/" || rule == "/.work" || rule == ".work") found = 1
  }
  END { exit !found }
' "$exclude_file"; then
  printf 'shared .work directory is not excluded in %s\n' "$exclude_file" >&2
  exit 1
fi
if ! git -C "$repo_root" check-ignore -q "$work_root/protocol-export-wrapper-check"; then
  printf 'shared .work directory is not ignored by Git: %s\n' "$work_root" >&2
  exit 1
fi
mkdir -p "$work_root"
canonical_work_root="$(cd "$work_root" && pwd -P)"
work_path() {
  local requested="$1"
  local default="$2"
  local path="${!requested:-$default}"
  if [[ "$path" != /* ]]; then path="$PWD/$path"; fi
  case "$path" in
    "$work_root"|"$work_root"/*) ;;
    *)
      printf '%s must be inside %s: %s\n' "$requested" "$work_root" "$path" >&2
      exit 1
      ;;
  esac
  if [[ "$path" == *"/../"* || "$path" == */.. || "$path" == *"/./"* || "$path" == */. ]]; then
    printf '%s must not contain relative path components: %s\n' "$requested" "$path" >&2
    exit 1
  fi
  local probe="$path"
  local suffix=""
  while [[ ! -e "$probe" ]]; do
    local basename="${probe##*/}"
    suffix="/$basename$suffix"
    probe="${probe%/*}"
    [[ -n "$probe" ]] || probe="/"
  done
  if [[ ! -d "$probe" ]]; then
    printf '%s must resolve to a directory: %s\n' "$requested" "$probe" >&2
    exit 1
  fi
  local physical_probe="$(cd "$probe" && pwd -P)"
  local resolved="$physical_probe$suffix"
  case "$resolved" in
    "$canonical_work_root"|"$canonical_work_root"/*) ;;
    *)
      printf '%s resolves outside %s: %s\n' "$requested" "$canonical_work_root" "$resolved" >&2
      exit 1
      ;;
  esac
  printf '%s' "$resolved"
}
cargo_home="${CARGO_HOME:-$HOME/.cargo}"
cargo_bin="$(command -v cargo || true)"
kache_bin="$(command -v kache || true)"
if [[ -z "$cargo_bin" ]]; then cargo_bin="$cargo_home/bin/cargo"; fi
if [[ -z "$kache_bin" ]]; then kache_bin="$cargo_home/bin/kache"; fi
if [[ ! -x "$cargo_bin" ]]; then
  printf 'cargo executable not found: %s\n' "$cargo_bin" >&2
  exit 1
fi
if [[ ! -x "$kache_bin" ]]; then
  printf 'kache executable not found: %s\n' "$kache_bin" >&2
  exit 1
fi

TMPDIR="$(work_path TMPDIR "$work_root/tmp")"
CARGO_TARGET_DIR="$(work_path CARGO_TARGET_DIR "$work_root/tmp/sdk-server/protocol-export-target")"
export TMPDIR CARGO_TARGET_DIR
export CARGO_BUILD_JOBS=2
export RUSTC_WRAPPER="$kache_bin"
export A2_PROTOCOL_EXPORT_ROOT="$worktree_root"
mkdir -p "$TMPDIR" "$CARGO_TARGET_DIR"

manifest="$worktree_root/tools/protocol-export/Cargo.toml"
if [[ "${1:-}" == test ]]; then
  shift
  exec "$cargo_bin" test --manifest-path "$manifest" "$@"
fi
exec "$cargo_bin" run --manifest-path "$manifest" -- "$@"
