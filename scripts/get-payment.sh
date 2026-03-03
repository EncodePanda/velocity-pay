#!/usr/bin/env bash
set -euo pipefail

API_URL="${API_URL:-http://localhost:3000}"

if [ $# -eq 0 ]; then
  echo "Usage: $0 <payment-id>" >&2
  exit 1
fi

curl -s -w "\n" "$API_URL/payments/$1"
