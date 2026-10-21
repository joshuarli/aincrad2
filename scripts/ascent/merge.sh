#!/bin/zsh
# usage: merge.sh <branch> <floor-to-check>
cd "$(git rev-parse --show-toplevel)" || exit 1
export A2_BIN=${A2_BIN:-$PWD/target/release}; mkdir -p .work/tmp
b=$1; n=$2
git merge --no-edit lane/$b >.work/tmp/m.txt 2>&1
git diff --name-only --diff-filter=U > .work/tmp/u.txt
echo "$b conflicts: $(tr '\n' ' ' < .work/tmp/u.txt)"
while read f; do
  case "$f" in
    docs/ingredient-judgement.tsv) python3 -I scripts/ascent/resolve.py "$f" tsv;;
    content/rules/battle/work-stalking.kdl) python3 -I scripts/ascent/resolve.py "$f" kdl;;
    "") ;;
    *) echo "UNHANDLED $f"; exit 1;;
  esac
done < .work/tmp/u.txt
if [ -s .work/tmp/u.txt ]; then
  git add docs/ingredient-judgement.tsv content/rules/battle/work-stalking.kdl
  if rg -q '^(<<<<<<<|>>>>>>>)' docs/ingredient-judgement.tsv content/rules/battle/work-stalking.kdl; then echo MARKERS; exit 1; fi
  git commit -q --no-edit && echo committed
fi
sed -i '' '/^||||||| /d' docs/ingredient-judgement.tsv
if [ -n "$n" ]; then scripts/floor-check.sh $n >.work/tmp/fc.txt 2>&1; echo "floor $n exit $? $(head -1 .work/tmp/fc.txt | cut -c1-200)"; fi
