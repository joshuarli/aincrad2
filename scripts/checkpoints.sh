#!/usr/bin/env bash
# The checkpoint library: a few saved worlds to restart from, so that a question about a grown
# society costs a day or two of simulation instead of the weeks that led up to it.
#
#   scripts/checkpoints.sh             make the missing worlds, then check every checkpoint
#   scripts/checkpoints.sh NAME...     the same for the named worlds
#   scripts/checkpoints.sh --record    print the manifest rows this tree gives, for a pack that moved
#
# experiments/checkpoints.tsv is the manifest and says what every world is. The worlds go to
# checkpoints/NAME, which git ignores, and are made one at a time. Each keeps its release, its
# records and only the snapshots the manifest names, so any of them continues with
# `worldlab time-from checkpoints/NAME DAY DAYS` or `diagnose-from`.
#
# A check restores the checkpoint under this tree's program, compares its hash, plays one day
# and compares that hash too. A mismatch is a change of behaviour, or of the pack: find out
# which before recording new rows. WORLDLAB names a program to use instead of building one.
set -euo pipefail

root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
cd "$root"
manifest=experiments/checkpoints.tsv
out=checkpoints

record=0
if [ "${1:-}" = --record ]; then record=1; shift; fi
rows=$(grep -v -e '^#' -e '^$' "$manifest")
for name in "$@"; do
  if ! cut -f1 <<<"$rows" | grep -qx -- "$name"; then
    echo "scripts/checkpoints.sh: $manifest has no world '$name'" >&2; exit 2
  fi
done

if [ -n "${WORLDLAB:-}" ]; then worldlab=$WORLDLAB
else
  cargo build --locked --profile iteration -p a2-worldlab
  worldlab=${CARGO_TARGET_DIR:-target}${CARGO_BUILD_TARGET:+/$CARGO_BUILD_TARGET}/iteration/worldlab
fi

# The first string value of a key in worldlab's indented JSON.
value() { sed -n "s/^ *\"$1\": \"\\(.*\\)\",\\{0,1\\}\$/\\1/p" "$2" | sed -n "${3:-1}p"; }

mkdir -p "$out"
answer=$(mktemp)
trap 'rm -f "$answer"' EXIT
failed=0
while IFS=$'\t' read -r name profile seed players floors cap day pack state next; do
  if [ $# -gt 0 ] && [[ " $* " != *" $name "* ]]; then continue; fi
  world=$out/$name
  # DONE is written last, so a world without it was interrupted.
  if [ ! -f "$world/DONE" ]; then
    rm -rf "$world"
    echo "making $world: $players people, seed $seed, $floors floors, $cap days, $profile" >&2
    "$worldlab" world --no-history --profile "$profile" --seed "$seed" --players "$players" \
      --floors "$floors" --day-cap "$cap" -o "$world" >&2
    days=$(awk -F'\t' -v n="$name" '$1==n {printf "d%03d.bin ", $7}' <<<"$rows")
    for kept in "$world"/snapshots/*.bin; do
      if [[ " $days " != *" $(basename "$kept") "* ]]; then rm -f "$kept"; fi
    done
    rm -f "$world"/{fights,weekly,tuning}.bin "$world"/peak-state-bytes.txt
    touch "$world/DONE"
  fi
  if ! "$worldlab" diagnose-from "$world" "$day" 1 >"$answer"; then
    echo "FAILED $name day $day: it does not continue" >&2; failed=1; continue
  fi
  got_pack=$(value content_fingerprint "$answer")
  got_state=$(value checkpoint_hash "$answer")
  got_next=$(value hash "$answer")
  if [ "$record" = 1 ]; then
    printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$name" "$profile" "$seed" "$players" \
      "$floors" "$cap" "$day" "${got_pack:0:16}" "${got_state:0:16}" "${got_next:0:16}"
  elif [ "${got_pack:0:16} ${got_state:0:16} ${got_next:0:16}" = "$pack $state $next" ]; then
    echo "ok $name day $day"
  else
    echo "MISMATCH $name day $day (pack, checkpoint, a day on)" >&2
    echo "  recorded $pack $state $next" >&2
    echo "  got      ${got_pack:0:16} ${got_state:0:16} ${got_next:0:16}" >&2
    failed=1
  fi
done <<<"$rows"
exit "$failed"
