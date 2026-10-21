#!/bin/sh
set -u

root=$(git rev-parse --show-toplevel) || exit 2
cd "$root" || exit 2
test_root="$root/.work/tmp/floor-check-tests-$$"
fixture=$test_root/repo
output=$test_root/output
wrapper=$test_root/bin
if [ -n "${A2_BIN:-}" ]; then
  bin=$A2_BIN
elif [ -x "$root/target/iteration/a2-cardinal" ] && [ -x "$root/target/iteration/a2-cards" ]; then
  bin=target/iteration
else
  bin=.work/bin
fi
case $bin in
  /*) ;;
  *) bin=$root/$bin ;;
esac
real_cardinal=$bin/a2-cardinal
real_cards=$bin/a2-cards
mkdir -p "$test_root" || exit 2
trap 'rm -rf "$test_root"' EXIT HUP INT TERM
mkdir -p "$fixture" "$fixture/docs/floors" "$fixture/scripts" "$fixture/.work/tmp" "$wrapper" || exit 2
rsync -a --exclude icons/ content/ "$fixture/content/" || exit 2
rsync -a docs/floors/ "$fixture/docs/floors/" || exit 2
cp scripts/floor-check.sh "$fixture/scripts/floor-check.sh" || exit 2
git -C "$fixture" init -q || exit 2
cd "$fixture" || exit 2
export A2_BIN="$bin"

expect_failure() {
  expected=$1
  shift
  if "$@" > "$output" 2>&1; then
    echo "expected failure containing: $expected" >&2
    cat "$output" >&2
    exit 1
  fi
  if ! rg -F "$expected" "$output" >/dev/null; then
    cat "$output" >&2
    exit 1
  fi
}

cp "$fixture/content/pack.kdl" "$test_root/pack.kdl"
cp "$fixture/content/cards/pack-11/floor-11-country.json" "$test_root/country.json"
cp "$fixture/content/floors/11/moments.kdl" "$test_root/moments.kdl"
cp "$fixture/content/floors/11/larder.kdl" "$test_root/larder.kdl"
cp "$fixture/content/floors/11/shelf.kdl" "$test_root/shelf.kdl"

rm "$fixture/docs/floors/11-taft.md"
expect_failure "has no nonempty book for Floor 11" "$fixture/scripts/floor-check.sh" 11
cp "$root/docs/floors/11-taft.md" "$fixture/docs/floors/"

printf '{' > "$fixture/content/cards/pack-11/floor-11-country.json"
expect_failure "is not a parseable card part" "$fixture/scripts/floor-check.sh" 11
cp "$test_root/country.json" "$fixture/content/cards/pack-11/floor-11-country.json"

printf 'pack "world"\n' > "$fixture/content/floors/11/moments.kdl"
expect_failure "moments.kdl has no moment declaration" "$fixture/scripts/floor-check.sh" 11
cp "$test_root/moments.kdl" "$fixture/content/floors/11/moments.kdl"

printf 'pack "world"\n' > "$fixture/content/floors/11/larder.kdl"
expect_failure "larder.kdl contains no KDL declarations" "$fixture/scripts/floor-check.sh" 11
cp "$test_root/larder.kdl" "$fixture/content/floors/11/larder.kdl"

printf 'world {}\nbattle {}\n' > "$fixture/content/floors/11/larder.kdl"
expect_failure "larder.kdl contains no KDL declarations" "$fixture/scripts/floor-check.sh" 11
cp "$test_root/larder.kdl" "$fixture/content/floors/11/larder.kdl"

printf 'world {\n}\nbattle {\n}\n' > "$fixture/content/floors/11/larder.kdl"
expect_failure "larder.kdl contains no KDL declarations" "$fixture/scripts/floor-check.sh" 11
cp "$test_root/larder.kdl" "$fixture/content/floors/11/larder.kdl"

rm "$fixture/content/floors/11/shelf.kdl"
expect_failure "content/floors/11/shelf.kdl is missing" "$fixture/scripts/floor-check.sh" 11
cp "$test_root/shelf.kdl" "$fixture/content/floors/11/shelf.kdl"

expect_failure "floors 93..100 require --all-held" "$fixture/scripts/floor-check.sh" 93

cat > "$wrapper/a2-cardinal" <<'EOF'
#!/bin/sh
if [ "${1:-}" = codex-gaps ]; then
  printf '0 unsaid\n'
  exit 1
fi
exec "$A2_REAL_CARDINAL" "$@"
EOF
chmod +x "$wrapper/a2-cardinal"
ln -s "$real_cards" "$wrapper/a2-cards"
if A2_BIN="$wrapper" A2_REAL_CARDINAL="$real_cardinal" TMPDIR="$fixture/.work/tmp" "$fixture/scripts/floor-check.sh" 11 > "$output" 2>&1; then
  echo "floor-check accepted a nonzero codex-gaps exit" >&2
  exit 1
fi
rg -F 'codex-gaps exited nonzero: 0 unsaid' "$output" >/dev/null || { cat "$output" >&2; exit 1; }

cmp -s "$fixture/content/pack.kdl" "$test_root/pack.kdl" || { echo "floor-check changed pack.kdl" >&2; exit 1; }
cmp -s "$fixture/content/cards/pack-11/floor-11-country.json" "$test_root/country.json" || { echo "floor-check changed card source" >&2; exit 1; }
cmp -s "$fixture/content/floors/11/moments.kdl" "$test_root/moments.kdl" || { echo "floor-check changed KDL source" >&2; exit 1; }
cmp -s "$fixture/content/floors/11/larder.kdl" "$test_root/larder.kdl" || { echo "floor-check changed KDL source" >&2; exit 1; }
cmp -s "$fixture/content/floors/11/shelf.kdl" "$test_root/shelf.kdl" || { echo "floor-check changed KDL source" >&2; exit 1; }
echo "floor-check fixtures passed"
