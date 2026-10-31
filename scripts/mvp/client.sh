#!/usr/bin/env bash
set -euo pipefail

root=$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)
cd "$root"

command=${1:-dev}
case "$command" in
  dev|build) ;;
  *) printf 'usage: scripts/mvp/client.sh <dev|build>\n' >&2; exit 2 ;;
esac

scripts/mvp/realm.sh scene

if [ ! -d client/node_modules ]; then
  npm --prefix client install --no-audit --no-fund
fi

exec npm --prefix client run "$command"
