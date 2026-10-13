#!/usr/bin/env bash
# Runs a command under the platform's sampling profiler and writes the 25 hottest leaf
# functions (self time, whole process, all threads) to a summary file.
#
#   scripts/sample-run.sh SUMMARY COMMAND [ARG...]
#
# macOS uses /usr/bin/sample attached to the started process; Linux uses `perf record`
# around it. Without a profiler (no perf, or another OS) the command still runs, unsampled,
# and says so on stderr; no SUMMARY is written. The command's exit status is this script's.
set -euo pipefail

summary=$1; shift
raw=$(mktemp "${TMPDIR:-/tmp}/sample-run.XXXXXX")
trap 'rm -f "$raw" "$raw.log"' EXIT

case "$(uname -s)" in
Darwin)
	"$@" &
	pid=$!
	# The sampler ends when the process does; the duration is only an upper bound.
	sampled=0
	sample "$pid" 3600 1 -file "$raw" >"$raw.log" 2>&1 || sampled=$?
	wait "$pid"
	if test "$sampled" -ne 0; then
		cat "$raw.log" >&2
		echo "sample could not attach; the run may have finished before sampling began" >&2
		exit 1
	fi
	awk '/^Sort by top of stack/{on=1;next} on&&/^$/{exit} on&&n++<25' "$raw" > "$summary"
	;;
Linux)
	if ! command -v perf >/dev/null; then
		echo "perf is not installed: running without a sampled profile" >&2
		exec "$@"
	fi
	perf record -q -F 999 -o "$raw" -- "$@"
	perf report -i "$raw" --stdio --no-children --sort symbol 2>/dev/null | awk '/^#/||/^$/{next} n++<25' > "$summary"
	;;
*)
	echo "no sampling profiler known for $(uname -s): running without a sampled profile" >&2
	exec "$@"
	;;
esac
