#!/bin/bash
set -euo pipefail
reward=0
mkdir -p /logs/verifier
trap 'printf "%s\n" "$reward" > /logs/verifier/reward.txt' EXIT

checker=/tests/aincrad-fixtures
prepared_state=${AINCRAD_FIXTURE_PREPARED_STATE:?}
verifier_marker="${prepared_state%/*}/verifier-running"
: > "$verifier_marker"
"$checker" verify-live \
  --server-binary "${AINCRAD_FIXTURE_SERVER_BINARY:?}" \
  --database-url "${AINCRAD_FIXTURE_DATABASE_URL:?}" \
  --prepared-state "$prepared_state" \
  --fault-record "${AINCRAD_FAULT_RECORD:?}"
reward=1
