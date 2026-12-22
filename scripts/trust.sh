#!/usr/bin/env bash
# Runs the trust corpus: does an accelerated run predict what a change does to a reference one?
# The rule, the worlds and the changes are in experiments/trust/README.md, written before any run.
#
#   scripts/trust.sh OUT ACCELERATED.kdl [--seeds A..B] [--only NAME,NAME]
#
# ACCELERATED.kdl patches the tuning into the accelerated profile. OUT/PROFILE/ARM holds each
# finished arm and is kept, so an interrupted call goes on where it stopped. One world runs at a
# time. WORLDLAB names a program to use instead of building one.
set -euo pipefail

root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
cd "$root"
usage() { echo "usage: scripts/trust.sh OUT ACCELERATED.kdl [--seeds A..B] [--only NAME,NAME]" >&2; exit 2; }
[ $# -ge 2 ] || usage
out=$1 accelerated=$2; shift 2
seeds=201..208 only=
while [ $# -gt 0 ]; do
  case $1 in
    --seeds) seeds=${2:-}; shift 2 || usage;;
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
mkdir -p "$out/patches" "$out/reference" "$out/accelerated"

arms=$'unchanged\tnone\t'$'\n'$(grep -v '^#' experiments/trust/interventions.tsv)
while IFS=$'\t' read -r name _ lines; do
  if [ -n "$only" ] && [ "$name" != unchanged ] && [[ "$only" != *",$name,"* ]]; then continue; fi
  patch=$out/patches/$name.kdl
  { echo 'patch tuning {'; tr ';' '\n' <<<"$lines" | sed -e 's/^ */    /' -e '/^ *$/d'; echo '}'; } >"$patch"
  for profile in reference accelerated; do
    arm=$out/$profile/$name
    if [ -f "$arm/complete.json" ]; then continue; fi
    rm -rf "$arm"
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

awk -F'\t' '
  function interval(profile, name, m,   n,s,d,sum,square) {
    n=sum=square=0
    for (s in seeds) if ((profile,name,s,m) in at && (profile,"unchanged",s,m) in at) {d=at[profile,name,s,m]-at[profile,"unchanged",s,m]; n++; sum+=d; square+=d*d}
    found=n; mean=n?sum/n:0; error=n>1?sqrt((square-n*mean*mean)/(n-1)/n):0
    limit=n in student?student[n]:2; clear=n>1&&mean!=0&&(mean<0?-mean:mean)>=limit*error
  }
  BEGIN {
    split("levels deaths col kept careers", title, " "); worse[1]=-1; worse[2]=1; worse[3]=-1; worse[4]=-1; worse[5]=0
    # Two-sided 95 percent points of the t distribution, by the number of pairs.
    student[2]=12.706; student[3]=4.303; student[4]=3.182; student[5]=2.776; student[6]=2.571; student[7]=2.447; student[8]=2.365
  }
  {seeds[$3]; if (!($2 in known)) {known[$2]; names[++arms]=$2}; for (m=1;m<=5;m++) at[$1,$2,$3,m]=$(3+m); time[$1]+=$9; worlds[$1]++}
  END {
    print "measure\tchange\treference\t±\tclear\taccelerated\t±\tclear\tagrees"
    for (m=1;m<=5;m++) {
      tested=agree=0; promoted=""
      for (a=1;a<=arms;a++) {
        name=names[a]; if (name=="unchanged") continue
        interval("reference",name,m); rm=mean; re=error*limit; rc=clear
        interval("accelerated",name,m); same=(rm>0)==(mean>0)&&mean!=0
        if (rc) {tested++; agree+=same; if (clear&&rm*worse[m]>0&&mean*worse[m]<0) promoted=promoted" "name}
        printf "%s\t%s\t%.1f\t%.1f\t%s\t%.1f\t%.1f\t%s\t%s\n",title[m],name,rm,re,rc?"yes":"",mean,error*limit,clear?"yes":"",rc?(same?"yes":"NO"):""
      }
      verdict[m]=sprintf("%s: %d clear effects, %d agree, false promotions:%s: %s",title[m],tested,agree,promoted==""?" none":promoted, tested<5?"not tested":agree*5>=tested*4&&promoted==""?"trusted":"NOT trusted")
    }
    print ""
    for (m=1;m<=5;m++) print verdict[m]
    printf "simulation time a world: reference %.1f s, accelerated %.1f s\n",time["reference"]/worlds["reference"]/1e6,time["accelerated"]/worlds["accelerated"]/1e6
  }' "$out/worlds.tsv" | tee "$out/verdict.tsv"
