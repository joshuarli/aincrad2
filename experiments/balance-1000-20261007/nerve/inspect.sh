#!/usr/bin/env bash
set -euo pipefail
nerve_program=/home/josh/d/a2-perf-evidence-2026-10-07/mimalloc-program/worldlab
nerve_results=/home/josh/d/a2-balance-1000-2026-10-07/nerve
for nerve_variant in recurring-strain-s1 relief-s1 failure-strain-s1 failure-strain-s2-s42; do
    A2_WORKERS=1 "$nerve_program" health "$nerve_results/$nerve_variant" --json > "$nerve_results/$nerve_variant/health.stdout.json"
done
for nerve_variant in recurring-strain-s1 relief-s1 failure-strain-s1; do
    A2_WORKERS=1 "$nerve_program" stuck "$nerve_results/$nerve_variant/s1" > "$nerve_results/$nerve_variant/stuck.txt"
    A2_WORKERS=1 "$nerve_program" weekly "$nerve_results/$nerve_variant/s1" > "$nerve_results/$nerve_variant/weekly.txt"
done
for nerve_seed in 2 42; do
    A2_WORKERS=1 "$nerve_program" stuck "$nerve_results/failure-strain-s2-s42/s$nerve_seed" > "$nerve_results/failure-strain-s2-s42/stuck-s$nerve_seed.txt"
    A2_WORKERS=1 "$nerve_program" weekly "$nerve_results/failure-strain-s2-s42/s$nerve_seed" > "$nerve_results/failure-strain-s2-s42/weekly-s$nerve_seed.txt"
done
