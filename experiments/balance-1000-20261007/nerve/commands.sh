#!/usr/bin/env bash
# Reproduce isolated canonical diagnostics; choose fresh output paths on repeat.
set -euo pipefail
nerve_program=/home/josh/d/a2-perf-evidence-2026-10-07/mimalloc-program
nerve_results=/home/josh/d/a2-balance-1000-2026-10-07/nerve
for nerve_variant in recurring-strain relief failure-strain; do
    A2_WORKERS=1 "$nerve_program/worldlab" batch --seeds 1 --players 1000 --floors 3 --day-cap 30 \
        --content "$nerve_program/content" --battle-content "$nerve_program/content" --battle-text "$nerve_program/content" \
        --overlay "experiments/balance-1000-20261007/nerve/$nerve_variant.kdl" \
        -o "$nerve_results/$nerve_variant-s1" > "$nerve_results/$nerve_variant-s1.log" 2>&1
done
A2_WORKERS=1 "$nerve_program/worldlab" batch --seeds 2,42 --players 1000 --floors 3 --day-cap 30 \
    --content "$nerve_program/content" --battle-content "$nerve_program/content" --battle-text "$nerve_program/content" \
    --overlay experiments/balance-1000-20261007/nerve/failure-strain.kdl \
    -o "$nerve_results/failure-strain-s2-s42" > "$nerve_results/failure-strain-s2-s42.log" 2>&1
