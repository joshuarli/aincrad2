#!/bin/bash
set -euo pipefail
learning_program=/home/josh/d/a2-perf-evidence-2026-10-07/mimalloc-program/worldlab
learning_content=/home/josh/d/a2-perf-evidence-2026-10-07/mimalloc-program/content
learning_results=/home/josh/d/a2-balance-1000-2026-10-07/learning
for learning_variant in practice-low combat-practice; do
    A2_WORKERS=1 "$learning_program" batch --players 1000 --floors 3 --day-cap 30 --seeds 1 --content "$learning_content" --battle-content "$learning_content" --battle-text "$learning_content" --overlay "experiments/balance-1000-20261007/learning/$learning_variant.kdl" -o "$learning_results/$learning_variant-s1" > "$learning_results/$learning_variant-s1.log" 2>&1
    "$learning_program" health "$learning_results/$learning_variant-s1" --json > "$learning_results/$learning_variant-s1/health.json"
    "$learning_program" stuck "$learning_results/$learning_variant-s1/s1" > "$learning_results/$learning_variant-s1/stuck.txt"
    "$learning_program" weekly "$learning_results/$learning_variant-s1/s1" > "$learning_results/$learning_variant-s1/weekly.txt"
done
