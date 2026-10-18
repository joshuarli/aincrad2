#!/usr/bin/env bash
set -euo pipefail

script_dir="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
repo_root="$(git -C "$script_dir" rev-parse --show-toplevel)"
git_common_dir="$(git -C "$repo_root" rev-parse --path-format=absolute --git-common-dir)"
common_root="$(dirname "$git_common_dir")"
work_root="$common_root/.work"
target_root="$work_root/target/sdk-server-final-release"
output_path="$work_root/tmp/sdk-server/release-artifacts/a2-gateway"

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
    --target-dir)
      (($# >= 2)) || fail "--target-dir requires a path"
      target_root="$2"
      shift 2
      ;;
    --output)
      (($# >= 2)) || fail "--output requires a path"
      output_path="$2"
      shift 2
      ;;
    -h|--help)
      printf 'usage: %s [--target-dir .work/target/sdk-server-final-release] [--output .work/tmp/sdk-server/release-artifacts/a2-gateway]\n' "$0"
      exit 0
      ;;
    *)
      fail "unknown argument: $1"
      ;;
  esac
done

exclude_file="$git_common_dir/info/exclude"
cargo_home="${CARGO_HOME:-${HOME:?HOME must be set}/.cargo}"
cargo_bin="${CARGO_BIN_DIR:-$cargo_home/bin}"
export PATH="$cargo_bin:$PATH"
git -C "$common_root" check-ignore -q .work || fail ".work must be ignored through $exclude_file"
command -v python3 >/dev/null || fail "install Python 3"
mkdir -p "$work_root/tmp"
target_root="$(resolve_work_path "$target_root")"
output_path="$(resolve_work_path "$output_path")"
[[ "$(uname -s)" == Linux && "$(uname -m)" == x86_64 ]] || fail "gateway release artifacts require Linux x86_64"
command -v cargo >/dev/null || fail "install the pinned Rust toolchain with rustup"
command -v rustc >/dev/null || fail "install the pinned Rust toolchain with rustup"
[[ "$(rustc -vV | sed -n 's/^host: //p')" == x86_64-unknown-linux-musl ]] || fail "the gateway release artifact requires the pinned x86_64-unknown-linux-musl Rust host"

export CARGO_TARGET_DIR="$target_root"
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-2}"
export RUSTC_WRAPPER="${RUSTC_WRAPPER:-$cargo_bin/kache}"
export TMPDIR="$work_root/tmp"
[[ -x "$RUSTC_WRAPPER" ]] || fail "install kache at $RUSTC_WRAPPER and retry"
mkdir -p "$target_root" "$(dirname "$output_path")"

(
  cd "$repo_root"
  cargo rustc --locked --release -p a2-gateway --bin a2-gateway -- -C strip=debuginfo
)

gateway="$target_root/release/a2-gateway"
[[ -x "$gateway" ]] || fail "Cargo did not produce $gateway"
size_bytes="$(stat -c '%s' "$gateway")"
maximum_bytes=$((30 * 1024 * 1024))
((size_bytes <= maximum_bytes)) || fail "stripped gateway is ${size_bytes} bytes, above ${maximum_bytes} bytes"

temporary_output="$output_path.tmp.$$"
trap 'rm -f "$temporary_output"' EXIT
install -m 0755 "$gateway" "$temporary_output"
mv -f "$temporary_output" "$output_path"
trap - EXIT
printf 'gateway=%s\nbytes=%s\n' "$output_path" "$size_bytes"
