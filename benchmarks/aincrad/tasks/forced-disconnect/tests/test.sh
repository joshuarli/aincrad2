#!/bin/bash
set -euo pipefail
reward=0
mkdir -p /logs/verifier
trap 'printf "%s\n" "$reward" > /logs/verifier/reward.txt' EXIT

checker=/tests/aincrad-fixtures
"$checker" verify-live \
  --server-binary "${AINCRAD_FIXTURE_SERVER_BINARY:?}" \
  --database-url "${AINCRAD_FIXTURE_DATABASE_URL:?}" \
  --prepared-state "${AINCRAD_FIXTURE_PREPARED_STATE:?}" \
  --fault-record "${AINCRAD_FAULT_RECORD:?}"
reward=1
