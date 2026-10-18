#!/usr/bin/env bash
set -euo pipefail

worktree_root="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../.." && pwd)"
git_common_dir="$(git -C "$worktree_root" rev-parse --path-format=absolute --git-common-dir)"
repo_root="$(dirname "$git_common_dir")"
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

export TMPDIR="$repo_root/.work/tmp"
export CARGO_TARGET_DIR="$repo_root/.work/tmp/sdk-server/protocol-export-target"
export CARGO_BUILD_JOBS=2
export RUSTC_WRAPPER="$kache_bin"
mkdir -p "$TMPDIR" "$CARGO_TARGET_DIR"

manifest="$worktree_root/tools/protocol-export/Cargo.toml"
if [[ "${1:-}" == test ]]; then
  shift
  exec "$cargo_bin" test --manifest-path "$manifest" "$@"
fi
exec "$cargo_bin" run --manifest-path "$manifest" -- "$@"
