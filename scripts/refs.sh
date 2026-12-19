#!/usr/bin/env bash
# Reference runs for lanes to read: three seeds of the shipped tree at the current commit,
# with the program that made them beside them so `history` can re-render them later.
#
#   scripts/refs.sh [N]        (or `make refs [REF=N]`)
#
# Writes runs/refN/{r1,r3,r5} and runs/refN/worldlab, then runs/refN/DONE, and prints one
# line: `REFS runs/refN r1=... r3=... r5=... program=... commit=...`. Seeds and sizes:
#   r1  seed 1  100 people  30 days
#   r3  seed 3  200 people  60 days
#   r5  seed 5  200 people  60 days
#
# N defaults to the newest runs/ref<number> that has no DONE yet (so an interrupted call
# resumes), else the one after the newest. A run directory that already holds its
# history.html is kept; one without it was interrupted and is removed and made again. The
# three runs go side by side, so the wall time is the longest of them, not their sum.
# Paths are relative to the repository root, which is where `worldlab world -o` wants them:
# the target must not exist and its parent must.
set -euo pipefail

root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
cd "$root"

if [ $# -gt 1 ]; then echo "usage: scripts/refs.sh [N]" >&2; exit 2; fi
if [ $# -eq 1 ]; then
  case $1 in ''|*[!0-9]*) echo "scripts/refs.sh: N must be a number, got '$1'" >&2; exit 2;; esac
  n=$1
else
  newest=$(ls -d runs/ref[0-9]* 2>/dev/null | sed 's|^runs/ref||' | grep -E '^[0-9]+$' | sort -n | tail -n 1 || true)
  if [ -z "$newest" ]; then n=1
  elif [ -f "runs/ref$newest/DONE" ]; then n=$((newest + 1))
  else n=$newest; fi
fi
ref=runs/ref$n
mkdir -p "$ref"

# One builder per ref: two lanes asking for the same N must not both write it.
if ! mkdir "$ref/.lock" 2>/dev/null; then
  echo "scripts/refs.sh: $ref is being made by another call (remove $ref/.lock if it is not)" >&2
  exit 1
fi
trap 'rmdir "$ref/.lock" 2>/dev/null || true' EXIT

# Seed, people, days.
runs="1 100 30
3 200 60
5 200 60"

if [ -f "$ref/DONE" ]; then
  echo "$ref is already complete" >&2
else
  cargo build --profile iteration -p a2-worldlab --features presentation
  # The program is copied once; later calls keep the one that made the runs already here.
  if [ ! -x "$ref/worldlab" ]; then
    cp "${CARGO_TARGET_DIR:-target}${CARGO_BUILD_TARGET:+/$CARGO_BUILD_TARGET}/iteration/worldlab" "$ref/worldlab.tmp"
    chmod +x "$ref/worldlab.tmp"
    mv "$ref/worldlab.tmp" "$ref/worldlab"
  fi

  jobs=""
  while read -r seed people days; do
    run="$ref/r$seed"
    if [ -f "$run/history.html" ]; then echo "$run: kept" >&2; continue; fi
    if [ -e "$run" ]; then echo "$run: interrupted, made again" >&2; rm -rf "$run"; fi
    "$ref/worldlab" world --profile exercise --content content --seed "$seed" \
      --day-cap "$days" --players "$people" -o "$run" > "$ref/r$seed.log" 2>&1 &
    jobs="$jobs $!:$run"
  done <<< "$runs"

  failed=0
  for job in $jobs; do
    if ! wait "${job%%:*}"; then
      echo "scripts/refs.sh: ${job#*:} failed; its output is in ${job#*:}.log" >&2
      failed=1
    fi
  done
  [ "$failed" -eq 0 ] || exit 1

  for seed in 1 3 5; do
    [ -f "$ref/r$seed/history.html" ] || { echo "scripts/refs.sh: $ref/r$seed has no history.html" >&2; exit 1; }
  done
  commit=$(git rev-parse --short HEAD)
  if [ -n "$(git status --porcelain --untracked-files=no)" ]; then commit="$commit-dirty"; fi
  echo "commit=$commit" > "$ref/DONE"
fi

echo "REFS $ref r1=$ref/r1 r3=$ref/r3 r5=$ref/r5 program=$ref/worldlab $(cat "$ref/DONE")"
