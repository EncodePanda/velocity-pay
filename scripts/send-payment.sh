#!/usr/bin/env bash
set -euo pipefail

API_URL="${API_URL:-http://localhost:3000}"

USER_ID="${1:-user-alice}"
FROM_ACCOUNT="${2:-acc-alice-checking}"
TO_USER_ID="${3:-user-bob}"
AMOUNT="${4:-250.00}"

curl -s -w "\n" -X POST "$API_URL/payments" \
  -H "Content-Type: application/json" \
  -d "{
    \"user_id\": \"$USER_ID\",
    \"from_account\": \"$FROM_ACCOUNT\",
    \"to_user_id\": \"$TO_USER_ID\",
    \"amount\": $AMOUNT
  }"
