#!/bin/sh
set -u

n=${1:-}
own=${2:-}
case $n in
''|*[!0-9]*|0) echo "usage: floor-check.sh N [--own]" >&2; exit 2 ;; esac
case $own in
''|--own) ;; *) echo "usage: floor-check.sh N [--own]" >&2; exit 2 ;; esac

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
if [ "$own" = --own ]; then
  : >"$validate/gaps.own"
  below=$(sed -n '/^edge "floor-'"$n"'-stair"/,/^}/s/^ *from "\(.*\)"$/\1/p' "content/floors/$n/town.kdl" 2>/dev/null | head -n 1)
  while IFS= read -r line; do
    case $line in "0 unsaid") continue ;; error*) printf "%s\n" "$line" >>"$validate/gaps.own"; continue ;; esac
    t=${line#* }
    while :; do
      if [ "$t" = "$below" ]; then break; fi
      if grep -rqF -- "\"$t\"" "content/floors/$n" "content/cards/pack-$n" 2>/dev/null; then
        printf '%s\n' "$line" >>"$validate/gaps.own"
        break
      fi
      case $line in creature*) ;; *) break ;; esac
      case $t in *" "*) t=${t% *} ;; *) break ;; esac
    done
  done <"$validate/gaps.out"
  [ -s "$validate/gaps.own" ] || echo "0 unsaid" >"$validate/gaps.own"
  mv "$validate/gaps.own" "$validate/gaps.out"
fi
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
