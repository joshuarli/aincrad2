#!/bin/sh
# Runs the small-state exhaustive shards of the battle anatomy profile (R5) and prints the
# explored count and status of each. Run from the repository root with a built adapter and
# oracle (`make verification-smoke` builds both). Outputs go to .work/evidence/battle/.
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
out=.work/evidence/battle
mkdir -p "$out"
base=$(jaq -S -c . verification/corpus/battle/recipe/base.json)
bin=verification/adapter/target/verif/a2-verification
oracle=verification/lean/.lake/build/bin/oracle
for shard in parents loss-plain loss-grouped; do
  jaq -n -c -f verification/corpus/battle/recipe/exhaustive.jq --arg shard "$shard" --argjson base "$base" > "$out/exhaustive-$shard.jsonl"
  n=$(wc -l < "$out/exhaustive-$shard.jsonl")
  echo "shard $shard: $n cases"
  $bin conform --oracle "$oracle" --cases "$out/exhaustive-$shard.jsonl" --mode trace --workers 8 | tail -1
done
