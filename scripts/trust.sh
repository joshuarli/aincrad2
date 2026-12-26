#!/usr/bin/env bash
# Runs the trust corpus: does an accelerated run predict what a change does to a reference one?
# The rule, the worlds and the changes are in experiments/trust/README.md, written before any run.
#
#   scripts/trust.sh OUT ACCELERATED.kdl [--seeds A..B] [--only NAME,NAME] [--changes FILE]
#   scripts/trust.sh OUT ACCELERATED.kdl --study STUDY.json
#
# A study (experiments/trust/README.md, "Certificates") says the seeds and changes itself. OUT then holds the worlds of one
# program, pack and profile, and the verdict comes with its certificates.
# ACCELERATED.kdl patches the tuning into the accelerated profile. OUT/PROFILE/ARM holds each
# finished arm and is kept, so an interrupted call goes on where it stopped. One world runs at a
# time. WORLDLAB names a program to use instead of building one.
set -euo pipefail

root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
cd "$root"
usage() { echo "usage: scripts/trust.sh OUT ACCELERATED.kdl [--seeds A..B] [--only NAME,NAME] [--changes FILE] | --study STUDY.json" >&2; exit 2; }
[ $# -ge 2 ] || usage
out=$1 accelerated=$2; shift 2
seeds=201..208 only= changes=experiments/trust/interventions.tsv study=
while [ $# -gt 0 ]; do
  case $1 in
    --seeds) seeds=${2:-}; shift 2 || usage;;
    --changes) changes=${2:-}; shift 2 || usage;;
    --study) study=${2:-}; [ -f "$study" ] || usage; shift 2;;
    --only) only=,${2:-},; shift 2 || usage;;
    *) usage;;
  esac
done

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
if [ -n "$study" ]; then
  seeds=$(jq -r '.seeds.confirmation | join(",")' "$study") changes=$(jq -r .changes "$study")
  jq -e '.worlds == {players: 500, floors: 10, grown_days: 0, days: 15}' "$study" >/dev/null || { echo "scripts/trust.sh runs 500 people on 10 floors for 15 days from the first morning; $study asks for others" >&2; exit 2; }
  cmp "$accelerated" "experiments/$(jq -r .candidate "$study")-profile.kdl"
fi
frozen
mkdir -p "$out/patches" "$out/reference" "$out/accelerated"

arms=$'unchanged\tnone\t'$'\n'$(grep -v '^#' "$changes")
while IFS=$'\t' read -r name _ lines; do
  if [ -n "$only" ] && [ "$name" != unchanged ] && [[ "$only" != *",$name,"* ]]; then continue; fi
  patch=$out/patches/$name.kdl
  # A line of a change is `key value`, or `curve NAME X Y X Y ...`, which replaces that curve's points.
  tr ';' '\n' <<<"$lines" | awk '
    !NF {next}
    $1!="curve" {tuning=tuning "    " $1 " " $2 "\n"; next}
    {curves=curves "patch curve \"" $2 "\" {\n"; for (i=3;i<NF;i+=2) curves=curves "    point " $i " " $(i+1) "\n"; curves=curves "}\n"}
    END {printf "patch tuning {\n%s}\n%s", tuning, curves}' >"$patch"
  for profile in reference accelerated; do
    arm=$out/$profile/$name
    if [ -f "$arm/complete.json" ]; then continue; fi
    rm -rf "$arm"; frozen
    if [ "$profile" = reference ]; then settling=(--profile reference); else settling=(--overlay "$accelerated"); fi
    echo "$(date +%H:%M:%S) $profile $name" >&2
    timeout 1800 "$worldlab" batch --screen --seeds "$seeds" --players 500 --floors 10 --day-cap 15 \
      "${settling[@]}" --overlay "$patch" -o "$arm" >"$out/$profile-$name.log" 2>&1
  done
done <<<"$arms"

# seed, five measures and the simulation's time, for every world.
for arm in "$out"/reference/* "$out"/accelerated/*; do
  awk -F, -v profile="$(basename "$(dirname "$arm")")" -v name="$(basename "$arm")" '
    NR==1 {for (i=1;i<=NF;i++) head[i]=$i; next}
    {
      levels=kept=0; split("", count); split("", mean)
      for (i=1;i<=NF;i++) {
        if (head[i]=="seed") seed=$i
        else if (head[i]=="deaths") deaths=$i
        else if (head[i]=="ledger.col.held") col=$i
        else if (head[i]=="career_changes_per_player_permille") careers=$i
        else if (head[i]=="elapsed_micros") micros=$i
        else if (head[i] ~ /^commitments\..*\.kept$/) kept+=$i
        else if (head[i] ~ /^floor\.[0-9]+\.living\.level\.count$/) {split(head[i], part, "."); count[part[2]]=$i}
        else if (head[i] ~ /^floor\.[0-9]+\.living\.level\.mean_permille$/) {split(head[i], part, "."); mean[part[2]]=$i}
      }
      for (floor in count) levels+=count[floor]*mean[floor]/1000
      print profile"\t"name"\t"seed"\t"levels"\t"deaths"\t"col"\t"kept"\t"careers"\t"micros
    }' "$arm/metrics.csv"
done >"$out/worlds.tsv"

if [ -n "$study" ]; then frozen; "$worldlab" trust judge "$out"
else "$worldlab" trust table "levels:fewer deaths:more col:fewer kept:fewer careers:neither" "$out/worlds.tsv" | tee "$out/verdict.tsv"; fi
