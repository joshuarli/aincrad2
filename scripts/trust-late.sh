#!/usr/bin/env bash
# The trust corpus on grown worlds: does an accelerated run predict what a change does to floor clears, raids,
# deaths and what people are to one another? The rule is experiments/trust/README.md's, under "Grown worlds".
#
#   scripts/trust-late.sh OUT SEEDS [--changes FILE] [--only NAME,NAME] [--reference-only]
#   scripts/trust-late.sh OUT --study STUDY.json
#
# A study (experiments/trust/README.md, "Certificates") says the seeds, the changes, the worlds and the cheaper profile itself. OUT
# then holds the worlds of one program, pack and profile, and the verdict comes with its certificates.
# SEEDS is a range such as 21..28. Each seed's world grows once under the reference profile, to OUT/worlds/SEED, and every
# arm of both profiles continues that same world. A finished row is kept, with all its metrics beside it, so an interrupted call goes on where it stopped.
# One world runs at a time. WORLDLAB names a program to use instead of building one.
set -euo pipefail

root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
cd "$root"
usage() { echo "usage: scripts/trust-late.sh OUT A..B [--changes FILE] [--only NAME,NAME] [--reference-only] | OUT --study STUDY.json" >&2; exit 2; }
[ $# -ge 2 ] || usage
out=$1 study= candidate=accelerated players=500 floors=20 grown=20 days=8; shift
if [ "$1" = --study ]; then
  [ $# -eq 2 ] && [ -f "$2" ] || usage
  study=$2; shift 2
  seeds=$(jq -r '.seeds.confirmation[]' "$study") candidate=$(jq -r .candidate "$study")
  read -r players floors grown days < <(jq -r '.worlds | "\(.players) \(.floors) \(.grown_days) \(.days)"' "$study")
elif [[ $1 =~ ^([0-9]+)\.\.([0-9]+)$ ]]; then seeds=$(seq "${BASH_REMATCH[1]}" "${BASH_REMATCH[2]}"); shift
else usage; fi
changes=experiments/trust/interventions-late.tsv only= profiles="reference accelerated"
while [ $# -gt 0 ]; do
  case $1 in
    --changes) changes=${2:-}; [ -f "$changes" ] || usage; shift 2;;
    --only) only=,${2:-},; shift 2 || usage;;
    --reference-only) profiles=reference; shift;;
    *) usage;;
  esac
done
if [ -n "$study" ]; then changes=$(jq -r .changes "$study"); fi

if [ -n "${WORLDLAB:-}" ]; then worldlab=$WORLDLAB
else
  cargo build --locked --profile iteration -p a2-worldlab
  worldlab=${CARGO_TARGET_DIR:-target}${CARGO_BUILD_TARGET:+/$CARGO_BUILD_TARGET}/iteration/worldlab
fi
export A2_WORKERS=1
# A frozen corpus runs under the program it froze, and is checked again before each change and before it is judged.
if [ -z "$study" ] && [ -f "$out/identity.json" ]; then echo "$out holds a study; go on with --study" >&2; exit 2; fi
frozen() { if [ -n "$study" ]; then "$worldlab" trust begin "$study" "$out" 2>/dev/null || "$worldlab" trust begin "$study" "$out"; fi; }
if [ -n "$study" ]; then
  mkdir -p "$out"; [ -f "$out/worldlab" ] || cp "$worldlab" "$out/worldlab"
  worldlab=$(cd "$out" && pwd)/worldlab
fi
frozen
mkdir -p "$out/worlds" "$out/packs" "$out/reference" "$out/accelerated"

for seed in $seeds; do
  world=$out/worlds/$seed
  if [ -f "$world/DONE" ]; then continue; fi
  rm -rf "$world"
  echo "$(date +%H:%M:%S) growing $seed" >&2
  timeout 900 "$worldlab" world --no-history --profile reference --seed "$seed" --players "$players" --floors "$floors" \
    --day-cap "$grown" -o "$world" >"$out/worlds/$seed.log" 2>&1
  find "$world/snapshots" -name '*.bin' ! -name "$(printf 'd%03d.bin' "$grown")" -delete
  rm -f "$world"/{fights,weekly,tuning}.bin
  touch "$world/DONE"
done

# A pack is the shipped one, hard-linked, with its own tuning file. A line of a change is `key value`, or
# `curve NAME X Y X Y ...`, which replaces that curve's points.
pack() {
  local pack=$out/packs/$1 tuning=rules/world/tuning.kdl
  rm -rf "$pack"; cp -al content "$pack"; rm "$pack/$tuning"
  awk -v lines="$2" '
    BEGIN {
      n=split(lines, line, / *; */)
      for (i=1;i<=n;i++) {
        k=split(line[i], word, " "); if (!k) continue
        if (word[1]=="curve") {for (j=3;j<k;j+=2) curve[word[2]]=curve[word[2]] "    point " word[j] " " word[j+1] "\n"; left[word[2]]}
        else {value[word[1]]=line[i]; left[word[1]]}
      }
    }
    $1=="curve" {name=$2; gsub(/"/, "", name); if (name in curve) {print; printf "%s", curve[name]; delete left[name]; skip=1; next}}
    $0=="}" {skip=0}
    skip {next}
    $1 in value {print "    " value[$1]; delete left[$1]; next}
    {print}
    END {for (k in left) {print "no such tuning: " k > "/dev/stderr"; exit 1}}' "content/$tuning" >"$pack/$tuning"
}

arms=$'unchanged\tnone\t'$'\n'$(grep -v '^#' "$changes")
while IFS=$'\t' read -r name _ lines; do
  if [ -n "$only" ] && [ "$name" != unchanged ] && [[ "$only" != *",$name,"* ]]; then continue; fi
  made=
  for profile in $profiles; do
    mkdir -p "$out/$profile/$name"
    for seed in $seeds; do
      row=$out/$profile/$name/$seed.tsv
      if [ -s "$row" ]; then continue; fi
      if [ -z "$made" ]; then frozen; pack "$name" "$lines"; made=1; echo "$(date +%H:%M:%S) $name" >&2; fi
      began=${EPOCHREALTIME/./}
      timeout 900 "$worldlab" diagnose-from "$out/worlds/$seed" "$grown" "$days" --profile "${profile/accelerated/$candidate}" \
        --tuning "$out/packs/$name" --fork --measure </dev/null >"$out/answer.json"
      took=$((${EPOCHREALTIME/./}-began))
      # Days each floor won in the window stood open; fighters at a boss's muster; deaths; promises kept; friendships; levels; money held.
      jq -r --arg profile "$profile" --arg name "$name" --arg seed "$seed" --argjson took "$took" '
        .requested_end_minute as $end | .checkpoint_minute as $start | .metrics as $m
        | def total(pattern): [$m | to_entries[] | select(.key | test(pattern)) | .value] | add // 0;
        [$profile, $name, $seed,
          ([.floor_clears[] | select(.[1]>=$start) | ($end-.[1])/1440] | add // 0),
          total("^climb\\.floor[0-9]+\\.boss\\.raid_members$"), $m.deaths, total("^commitments\\..*\\.kept$"), $m.friendships,
          ([.days[].level_sum_change] | add), $m["ledger.col.held"], $took] | @tsv' "$out/answer.json" >"$row.part"
      jq -c .metrics "$out/answer.json" | gzip >"${row%.tsv}.json.gz"
      mv "$row.part" "$row"
    done
  done
  rm -rf "$out/packs/$name"
done <<<"$arms"

cat "$out"/reference/*/*.tsv "$out"/accelerated/*/*.tsv 2>/dev/null >"$out/worlds.tsv" || true
if [ -n "$study" ]; then frozen; "$worldlab" trust judge "$out"
else "$worldlab" trust table "clears:fewer raiders:fewer deaths:more kept:fewer friends:fewer levels:fewer money:fewer" "$out/worlds.tsv" | tee "$out/verdict.tsv"; fi
