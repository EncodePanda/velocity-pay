#!/bin/sh
set -e

EMULATOR_HOST="${SPANNER_EMULATOR_REST:-spanner-emulator:9020}"

MAX_RETRIES=15
RETRY_INTERVAL=2
ATTEMPT=0

echo "Waiting for Spanner emulator to be ready..."
until curl -sf "http://${EMULATOR_HOST}/v1/projects/local-project/instances" > /dev/null 2>&1; do
  ATTEMPT=$((ATTEMPT + 1))
  if [ "$ATTEMPT" -ge "$MAX_RETRIES" ]; then
    echo "ERROR: Spanner emulator not ready after $((MAX_RETRIES * RETRY_INTERVAL))s. Giving up."
    exit 1
  fi
  echo "  emulator not ready, retrying in ${RETRY_INTERVAL}s... (attempt ${ATTEMPT}/${MAX_RETRIES})"
  sleep "$RETRY_INTERVAL"
done
echo "Emulator is ready."

echo "Creating Spanner instance..."
curl -s -X POST "http://${EMULATOR_HOST}/v1/projects/local-project/instances" \
  -H "Content-Type: application/json" \
  -d '{
    "instanceId": "velocity-instance",
    "instance": {
      "config": "emulator-config",
      "displayName": "Velocity Instance",
      "nodeCount": 1
    }
  }'

echo ""
echo "Creating Spanner database with tables..."
curl -s -X POST "http://${EMULATOR_HOST}/v1/projects/local-project/instances/velocity-instance/databases" \
  -H "Content-Type: application/json" \
  -d '{
    "createStatement": "CREATE DATABASE `velocity-db`",
    "extraStatements": [
      "CREATE TABLE payments (payment_id STRING(36) NOT NULL, user_id STRING(36) NOT NULL, from_account STRING(36) NOT NULL, to_user_id STRING(36) NOT NULL, amount FLOAT64 NOT NULL, status STRING(20) NOT NULL, created_at TIMESTAMP NOT NULL OPTIONS (allow_commit_timestamp=true), updated_at TIMESTAMP NOT NULL OPTIONS (allow_commit_timestamp=true)) PRIMARY KEY (payment_id)",
      "CREATE TABLE ledger_entries (entry_id STRING(36) NOT NULL, payment_id STRING(36) NOT NULL, account_id STRING(36) NOT NULL, delta FLOAT64 NOT NULL, created_at TIMESTAMP NOT NULL OPTIONS (allow_commit_timestamp=true)) PRIMARY KEY (entry_id)",
      "CREATE TABLE risk_decisions (payment_id STRING(36) NOT NULL, decision STRING(20) NOT NULL, score FLOAT64 NOT NULL, reason_code STRING(50) NOT NULL, decided_at TIMESTAMP NOT NULL OPTIONS (allow_commit_timestamp=true)) PRIMARY KEY (payment_id)"
    ]
  }'

echo ""
echo "Spanner initialization complete."
