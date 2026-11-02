#!/usr/bin/env bash
# Runs a command and writes its wall time, user CPU, peak resident size and exit status as JSON.
#
#   scripts/measure-run.sh OUT.json -- COMMAND [ARG...]
#
# peak_rss_bytes is the kernel's high-water mark for the largest single process.
# sampled_peak_rss_bytes is the largest sum over the whole process tree, sampled every two
# seconds, which is what counts against host memory when a command runs several workers.
# The command's exit status is this script's.
set -euo pipefail

if test $# -lt 3 || test "$2" != "--"; then
	echo "usage: scripts/measure-run.sh OUT.json -- COMMAND [ARG...]" >&2
	exit 2
fi
out=$1
shift 2

scratch=$(mktemp -d "${TMPDIR:-.}/measure-run.XXXXXX")
trap 'rm -rf "$scratch"' EXIT

case "$(uname -s)" in
Darwin) /usr/bin/time -l -o "$scratch/time" "$@" & ;;
Linux) /usr/bin/time -f '%e real %U user %M kib' -o "$scratch/time" "$@" & ;;
*) echo "measure-run: no resource timer known for $(uname -s)" >&2; exit 2 ;;
esac
timer=$!
trap 'kill -TERM "$timer" 2>/dev/null || true; rm -rf "$scratch"' EXIT INT TERM

tree_rss_kib() {
	ps -axo pid=,ppid=,rss= | awk -v root="$1" '
		{ parent[$1] = $2; rss[$1] = $3 }
		END {
			total = 0
			for (pid in rss) {
				at = pid
				while (at != "" && at != 0 && at != 1) {
					if (at == root) { total += rss[pid]; break }
					at = parent[at]
				}
			}
			print total
		}'
}

sampled=0
while kill -0 "$timer" 2>/dev/null; do
	now=$(tree_rss_kib "$timer")
	if test "$now" -gt "$sampled"; then sampled=$now; fi
	sleep 2
done
set +e
wait "$timer"
status=$?
set -e
trap 'rm -rf "$scratch"' EXIT

case "$(uname -s)" in
Darwin)
	read -r real user < <(awk '/ real / { print $1, $3 }' "$scratch/time")
	peak=$(awk '/maximum resident set size/ { print $1 }' "$scratch/time")
	;;
Linux)
	read -r real user kib < <(awk '/ real / { print $1, $3, $5 }' "$scratch/time")
	peak=$((kib * 1024))
	;;
esac

ms() { awk -v seconds="$1" 'BEGIN { printf "%d", seconds * 1000 + 0.5 }'; }
printf '{"wall_ms":%s,"user_ms":%s,"peak_rss_bytes":%s,"sampled_peak_rss_bytes":%s,"exit":%s}\n' \
	"$(ms "$real")" "$(ms "$user")" "$peak" "$((sampled * 1024))" "$status" > "$out"
cat "$out"
exit "$status"
