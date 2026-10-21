#!/bin/sh
set -u

n=${1:-}
all_held=
case $n in
''|*[!0-9]*|0) echo "usage: floor-check.sh N [--all-held]" >&2; exit 2 ;;
esac
if [ "$n" -lt 11 ] || [ "$n" -gt 100 ]; then echo "floor-check: N must be 11..100" >&2; exit 2; fi
shift
for option in "$@"; do
  case $option in
  --all-held) [ -z "$all_held" ] || { echo "usage: floor-check.sh N [--all-held]" >&2; exit 2; }; all_held=1 ;;
  *) echo "usage: floor-check.sh N [--all-held]" >&2; exit 2 ;;
  esac
done
if [ "$n" -ge 93 ] && [ -z "$all_held" ]; then
  echo "floor-check: floors 93..100 require --all-held because Floor 93 refers to Floor 94's Seed Ape" >&2
  exit 2
fi

root=$(git rev-parse --show-toplevel) || exit 2
cd "$root" || exit 2
mkdir -p .work/tmp || exit 2
TMPDIR="$root/.work/tmp"
export TMPDIR

if [ -n "${A2_BIN:-}" ]; then
  bin=$A2_BIN
elif [ -x target/iteration/a2-cardinal ] && [ -x target/iteration/a2-cards ]; then
  bin=target/iteration
elif [ -x .work/bin/a2-cardinal ]; then
  bin=.work/bin
else
  bin=target/iteration
fi
cardinal=$bin/a2-cardinal
cards=$bin/a2-cards
[ -x "$cardinal" ] || { echo "floor-check: $cardinal not found" >&2; exit 2; }
[ -x "$cards" ] || { echo "floor-check: $cards not found" >&2; exit 2; }

status=0
problem() { echo "floor-check: $*"; status=1; }
is_book_justified_empty_module() {
  case "$1/$2" in
  82/library|82/quests|\
  87/library|87/lodgings|87/making|87/quests|87/shelf|\
  88/dungeon|88/dwellings|88/quests|\
  89/dungeon|89/quests|89/whimsy-codex|\
  90/library|90/quests|90/whimsy-codex|\
  91/dungeon|91/dwellings|91/library|91/lodgings|91/making|91/quests|91/shelf|\
  92/dungeon|92/dwellings|92/lodgings|92/quests|\
  93/dungeon|93/dwellings|93/lodgings|93/making|93/quests|93/shelf|\
  94/dungeon|94/dwellings|94/lodgings|94/making|94/quests|94/shelf|94/whimsy-codex|94/whimsy-larder|\
  95/dungeon|95/dwellings|95/library|95/lodgings|95/quests|95/whimsy-larder|\
  96/dwellings|96/lodgings|96/quests|96/whimsy-larder|\
  97/dwellings|97/library|97/lodgings|97/quests|97/whimsy-codex|\
  98/dwellings|98/lodgings|98/quests|98/whimsy-codex|98/whimsy-larder|\
  99/dwellings|99/lodgings|99/whimsy-codex|\
  100/dungeon|100/dwellings|100/field-boss|100/game|100/gardens|100/larder|100/library|100/lodgings|100/making|100/quests|100/shelf|100/waters|100/whimsy-codex|100/whimsy-larder)
    return 0
    ;;
  *) return 1 ;;
  esac
}
has_kdl_declaration() {
  awk '
    {
      line = $0
      sub(/^[[:space:]]+/, "", line)
      sub(/[[:space:]]+$/, "", line)
      if (line == "" || substr(line, 1, 2) == "//" || line ~ /^pack[[:space:]]/) next
      if (line == "world {}" || line == "battle {}" || line == "world {" || line == "battle {" || line == "}") next
      found = 1
    }
    END { exit !found }
  ' "$1"
}

if [ -n "$all_held" ]; then
  check_first=11
  check_last=100
  list=$(seq -s ' ' 1 100)
else
  check_first=$n
  check_last=$n
  list=$(seq -s ' ' 1 "$n")
fi

for checked in $(seq "$check_first" "$check_last"); do
  dir=content/floors/$checked
  cards_dir=content/cards/pack-$checked
  book_found=0
  for book in "docs/floors/$checked"-*.md; do
    case $book in *-stratum.md) continue ;; esac
    if [ -s "$book" ]; then book_found=1; break; fi
  done
  [ "$book_found" -eq 1 ] || problem "docs/floors has no nonempty book for Floor $checked"
  [ -d "$dir" ] || { problem "$dir is missing"; continue; }

  for file in world boss field-boss labyrinth dungeon codex whimsy-codex whimsy-larder moments larder items town dwellings lodgings workshop making shelf waters game gardens library quests; do
    [ -f "$dir/$file.kdl" ] || problem "$dir/$file.kdl is missing"
    if [ -f "$dir/$file.kdl" ] && ! has_kdl_declaration "$dir/$file.kdl"; then
      is_book_justified_empty_module "$checked" "$file" || problem "$dir/$file.kdl contains no KDL declarations and has no book-justified empty-module exception"
    fi
  done
  if ! rg -q '^moment "' "$dir/moments.kdl" 2>/dev/null; then
    problem "$dir/moments.kdl has no moment declaration"
  fi

  bestiary_cards=$cards_dir/floor-$checked-bestiary.json
  country_cards=$cards_dir/floor-$checked-country.json
  places_cards=$cards_dir/floor-$checked-places.json
  for file in "$bestiary_cards" "$country_cards" "$places_cards"; do
    [ -f "$file" ] || problem "$file is missing"
  done
  for file in "$cards_dir"/floor-"$checked"-*.json; do
    [ -f "$file" ] || continue
    if ! jaq -e 'type == "object" and (.part | type == "string") and (.cards | type == "array")' "$file" >/dev/null 2>&1; then
      problem "$file is not a parseable card part"
    fi
  done
  for kind in bestiary country places; do
    file=$cards_dir/floor-$checked-$kind.json
    if [ -f "$file" ] && ! jaq -e "type == \"object\" and .part == \"floor-$checked-$kind\" and (.cards | type == \"array\") and (.cards | length > 0)" "$file" >/dev/null 2>&1; then
      problem "$file has no valid floor-$checked-$kind part"
    fi
  done

  needs_shelf=0
  for file in "$cards_dir"/floor-"$checked"-*.json; do
    [ -f "$file" ] || continue
    if jaq -e '[.cards[] | select(.card == "remedy" or .card == "field-tool" or .card == "utility-tool")] | length > 0' "$file" >/dev/null 2>&1; then
      needs_shelf=1
    fi
  done
  if [ "$needs_shelf" -eq 1 ] && [ ! -f "$dir/shelf.kdl" ]; then
    problem "$dir/shelf.kdl is required by its remedy or field-tool cards"
  fi

  if [ -f "$bestiary_cards" ] && jaq -e '[.cards[] | select(.card == "monster")] | length > 0' "$bestiary_cards" >/dev/null 2>&1; then
    bestiary_found=0
    for file in "$dir"/bestiary/*.kdl; do
      if [ -f "$file" ]; then bestiary_found=1; break; fi
    done
    [ "$bestiary_found" -eq 1 ] || problem "$dir/bestiary holds no .kdl"
  fi
done

[ "$status" -eq 0 ] || exit "$status"

validate=$(mktemp -d "$root/.work/tmp/floor-check.XXXXXX") || exit 2
trap 'rm -rf "$validate"' EXIT HUP INT TERM
rsync -a --exclude icons/ content/ "$validate/" || exit 2
mkdir "$validate/icons" || exit 2
sed "s/^floors .*/floors $list/" "$validate/pack.kdl" > "$validate/pack.kdl.new" &&
  mv "$validate/pack.kdl.new" "$validate/pack.kdl" || exit 2
grep -qx "floors $list" "$validate/pack.kdl" || { echo "floor-check: pack.kdl has no floors line to rewrite" >&2; exit 1; }

if ! "$cardinal" build "$validate" -o "$validate/world.pack" >"$validate/build.out" 2>&1; then
  problem "build failed: $(tail -n 1 "$validate/build.out")"
fi
if ! "$cardinal" check-bridge "$validate" "$validate" >"$validate/bridge.out" 2>&1; then
  problem "check-bridge failed: $(tail -n 1 "$validate/bridge.out")"
fi
if ! "$cardinal" codex-gaps "$validate" >"$validate/gaps.out" 2>&1; then
  problem "codex-gaps exited nonzero: $(tail -n 1 "$validate/gaps.out")"
fi
if [ -f "$validate/gaps.out" ]; then
  gaps=$(rg -v 'warning:' "$validate/gaps.out" | wc -l | tr -d ' ')
  if [ "$(tail -n 1 "$validate/gaps.out")" != "0 unsaid" ] || [ "$gaps" != 1 ]; then
    problem "codex-gaps is not clean: $(tail -n 1 "$validate/gaps.out") ($gaps lines in $validate/gaps.out)"
  fi
fi

set -- content/cards/pack-01 content/cards/pack-04/corrected content/cards/pack-05/corrected
for stratum in marches lakes deep-woods bloom iron-and-ice old-works last-charted crown; do
  case $stratum in
  marches) first=11 ;;
  lakes) first=21 ;;
  deep-woods) first=31 ;;
  bloom) first=41 ;;
  iron-and-ice) first=51 ;;
  old-works) first=61 ;;
  last-charted) first=71 ;;
  crown) first=81 ;;
  esac
  if [ "$first" -le "$check_last" ]; then set -- "$@" "content/cards/$stratum"; fi
done
for checked in $(seq 11 "$check_last"); do
  set -- "$@" "content/cards/pack-$checked"
done
if ! "$cards" check-cards "$@" --world "$validate" --battle "$validate" >"$validate/cards.out" 2>&1; then
  problem "check-cards failed: $(tail -n 1 "$validate/cards.out")"
fi

exit "$status"
