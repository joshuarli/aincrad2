#!/bin/sh
set -u

n=${1:-}
case $n in
''|*[!0-9]*|0) echo "usage: floor-check.sh N" >&2; exit 2 ;; esac

root=$(git rev-parse --show-toplevel) || exit 2
cd "$root" || exit 2

if [ -n "${A2_BIN:-}" ]; then
  bin=$A2_BIN
elif [ -x .work/bin/a2-cardinal ]; then
  bin=.work/bin
else
  bin=target/iteration
fi
cardinal=$bin/a2-cardinal
[ -x "$cardinal" ] || { echo "floor-check: $cardinal not found" >&2; exit 2; }

validate=.work/validate
rm -rf "$validate"
mkdir -p "$validate" || exit 2
rsync -a --exclude icons/ content/ "$validate/" || exit 2
mkdir "$validate/icons"

list=$(seq -s ' ' 1 "$n")
sed "s/^floors .*/floors $list/" "$validate/pack.kdl" > "$validate/pack.kdl.new" &&
  mv "$validate/pack.kdl.new" "$validate/pack.kdl" || exit 2
grep -qx "floors $list" "$validate/pack.kdl" || { echo "floor-check: pack.kdl has no floors line to rewrite"; exit 1; }

status=0
problem() { echo "floor-check: $*"; status=1; }

"$cardinal" build "$validate" -o "$validate/world.pack" >"$validate/build.out" 2>&1 ||
  { problem "build failed: $(tail -n 1 "$validate/build.out")"; }
"$cardinal" check-bridge "$validate" "$validate" >"$validate/bridge.out" 2>&1 ||
  { problem "check-bridge failed: $(tail -n 1 "$validate/bridge.out")"; }

"$cardinal" codex-gaps "$validate" >"$validate/gaps.out" 2>&1
gaps=$(wc -l <"$validate/gaps.out" | tr -d ' ')
if [ "$(tail -n 1 "$validate/gaps.out")" != "0 unsaid" ] || [ "$gaps" != 1 ]; then
  problem "codex-gaps is not clean: $(tail -n 1 "$validate/gaps.out") ($gaps lines in $validate/gaps.out)"
fi

dir=content/floors/$n
required="world boss field-boss labyrinth dungeon codex whimsy-codex whimsy-larder moments larder items town dwellings lodgings workshop making shelf waters game gardens library quests"
if [ ! -d "$dir" ]; then
  problem "$dir is missing"
else
  for f in $required; do
    [ -f "$dir/$f.kdl" ] || problem "$dir/$f.kdl is missing"
  done
  [ -n "$(find "$dir/bestiary" -name '*.kdl' 2>/dev/null | head -n 1)" ] ||
    problem "$dir/bestiary holds no .kdl"
fi

exit $status
