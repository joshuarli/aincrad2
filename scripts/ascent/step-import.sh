#!/bin/zsh
cd "$(git rev-parse --show-toplevel)" || exit 1
N=$1
mkdir -p .work/tmp/held
for n in $(seq $((N+1)) 100); do [ -d content/floors/$n ] && mv content/floors/$n .work/tmp/held/; done
scripts/ascent/import-through.sh $N > .work/tmp/imp$N.txt 2>&1; rc=$?
for n in $(seq $((N+1)) 100); do [ -d .work/tmp/held/$n ] && mv .work/tmp/held/$n content/floors/; done
echo "import $N rc=$rc: $(tail -1 .work/tmp/imp$N.txt | cut -c1-200)"; [ $rc != 0 ] && tail -3 .work/tmp/imp$N.txt | cut -c1-250
