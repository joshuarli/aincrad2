#!/bin/bash
set -euo pipefail
reward=0
mkdir -p /logs/verifier
trap 'printf "%s\n" "$reward" > /logs/verifier/reward.txt' EXIT
archive="${AINCRAD_ARCHIVE:-/logs/aincrad/archive}"
worldlab="${AINCRAD_WORLDLAB:-/usr/local/bin/worldlab}"
checker="/tests/aincrad-fixtures"
"$worldlab" sdk-session-verify "$archive"
"$checker" check --archive "$archive" --scenario "$AINCRAD_SCENARIO" --seed "$AINCRAD_SEED" --actor "$AINCRAD_ACTOR" --deadline-minutes "$AINCRAD_DEADLINE_MINUTES" --release-id "$AINCRAD_RELEASE_ID"
reward=1
