#!/bin/sh
set -u

n=${1:-}
own=
all_held=
case $n in
''|*[!0-9]*|0) echo "usage: floor-check.sh N [--own] [--all-held]" >&2; exit 2 ;; esac
shift
for option in "$@"; do
  case $option in
  --own) [ -z "$own" ] || { echo "usage: floor-check.sh N [--own] [--all-held]" >&2; exit 2; }; own=1 ;;
  --all-held) [ -z "$all_held" ] || { echo "usage: floor-check.sh N [--own] [--all-held]" >&2; exit 2; }; all_held=1 ;;
  *) echo "usage: floor-check.sh N [--own] [--all-held]" >&2; exit 2 ;;
  esac
done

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

if [ -n "$all_held" ]; then
  list=$(seq -s ' ' 1 100)
else
  list=$(seq -s ' ' 1 "$n")
fi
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
if [ -n "$own" ]; then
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
gaps=$(rg -v 'warning:' "$validate/gaps.out" | wc -l | tr -d ' ')
if [ "$(tail -n 1 "$validate/gaps.out")" != "0 unsaid" ] || [ "$gaps" != 1 ]; then
  problem "codex-gaps is not clean: $(tail -n 1 "$validate/gaps.out") ($gaps lines in $validate/gaps.out)"
fi

required="world boss field-boss labyrinth dungeon codex whimsy-codex whimsy-larder moments larder items town dwellings lodgings workshop making shelf waters game gardens library quests"
if [ -n "$all_held" ] && [ "$n" -ge 11 ]; then
  check_first=11
else
  check_first=$n
fi
for checked in $(seq "$check_first" "$n"); do
  dir=content/floors/$checked
  if [ ! -d "$dir" ]; then
    problem "$dir is missing"
  else
    for f in $required; do
      [ -f "$dir/$f.kdl" ] || problem "$dir/$f.kdl is missing"
    done
    bestiary_cards=content/cards/pack-$checked/floor-$checked-bestiary.json
    if [ -f "$bestiary_cards" ] && jaq -e '[.cards[] | select(.card == "monster")] | length > 0' "$bestiary_cards" >/dev/null; then
      [ -n "$(find "$dir/bestiary" -name '*.kdl' 2>/dev/null | head -n 1)" ] ||
        problem "$dir/bestiary holds no .kdl"
    fi
  fi
done

exit $status
