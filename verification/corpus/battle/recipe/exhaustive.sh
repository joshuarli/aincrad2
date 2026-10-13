#!/bin/sh
# Runs the small-state exhaustive shards of the battle anatomy profile (R5) and prints the
# explored count and status of each. Run from the repository root with a built adapter and
# oracle. Set A2_VERIFICATION_BIN, A2_ORACLE and A2_EVIDENCE to select caller-owned inputs
# and output; the default output is .work/evidence/battle/.
#
# Domain (stated completely):
#   bodies          4 parts; every parent array over {none, 0..3} minus self (256), of which
#                   125 are forests; the 131 others contain a cycle and must be refused.
#   vital subsets   all 16 subsets of the 4 parts carry the vital tag.
#   survival        plain (no groups) and grouped (every vital part in one group).
#   alphabet        `destroy` of each of the 4 parts, on actor 1; actors 0 and 2 stand by.
#   depth           2: all 16 ordered pairs, including a part destroyed twice.
#   shards          parents: 256 cases, no steps.
#                   loss-plain: 125 x 16 x 16 = 32000 cases.
#                   loss-grouped: 32000 cases.
# Each case is compared in trace mode against the oracle, with validity checked at every state.
set -eu
ROOT=$(pwd)
if [ "${A2_VERIFICATION_BIN+x}" = x ]; then
  [ -n "$A2_VERIFICATION_BIN" ] || { echo "A2_VERIFICATION_BIN must not be empty" >&2; exit 2; }
else
  A2_VERIFICATION_BIN=$ROOT/verification/adapter/target/verif/a2-verification
fi
if [ "${A2_ORACLE+x}" = x ]; then
  [ -n "$A2_ORACLE" ] || { echo "A2_ORACLE must not be empty" >&2; exit 2; }
else
  A2_ORACLE=$ROOT/verification/lean/.lake/build/bin/oracle
fi
if [ "${A2_EVIDENCE+x}" = x ]; then
  [ -n "$A2_EVIDENCE" ] || { echo "A2_EVIDENCE must not be empty" >&2; exit 2; }
else
  A2_EVIDENCE=$ROOT/.work/evidence
fi
[ -x "$A2_VERIFICATION_BIN" ] || { echo "verification adapter is not executable: $A2_VERIFICATION_BIN" >&2; exit 2; }
[ -f "$A2_ORACLE" ] || { echo "oracle is not a regular file: $A2_ORACLE" >&2; exit 2; }
out=$A2_EVIDENCE/battle
mkdir -p "$out"
base=$(jaq -S -c . verification/corpus/battle/recipe/base.json)
for shard in parents loss-plain loss-grouped; do
  jaq -n -c -f verification/corpus/battle/recipe/exhaustive.jq --arg shard "$shard" --argjson base "$base" > "$out/exhaustive-$shard.jsonl"
  n=$(wc -l < "$out/exhaustive-$shard.jsonl")
  echo "shard $shard: $n cases"
  cases=$out/exhaustive-$shard.jsonl
  # Keep the full producer transcript beside its cases for per-case completion checks.
  raw=$cases.conform.log
  if "$A2_VERIFICATION_BIN" conform --oracle "$A2_ORACLE" --cases "$cases" --mode trace --workers 8 > "$raw" 2>&1; then
    :
  else
    status=$?
    cat "$raw" >&2
    echo "battle conform failed for shard $shard with status $status; retained $cases and $raw" >&2
    exit "$status"
  fi
  if result=$(tail -1 "$raw"); then
    :
  else
    status=$?
    echo "could not read final conform result from $raw" >&2
    exit "$status"
  fi
  echo "$result"
done
