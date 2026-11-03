#!/usr/bin/env bash
# ---------------------------------------------------------------------------
# Smoke test for authentication / authorization (P1.2 + P1.3).
#
#   ./rust-backend/scripts/smoke_auth.sh
#
# Verifies:
#   1. public endpoints stay public
#   2. protected endpoints reject requests without a token (401)
#   3. login reads users from the DB with PBKDF2 hashes (wrong password -> 401)
#   4. module guard rejects roles without the module (403)
#   5. `readonly` may GET but not POST (403)
#   6. admin may act on behalf of another employee for HRM (X-Employee-Id)
# ---------------------------------------------------------------------------
set -euo pipefail

BASE_URL="${BASE_URL:-http://localhost:8080}"
EMP_001="55555555-5555-4555-8555-555555555501"

say() { printf '\n\033[1m%s\033[0m\n' "$*"; }

# expect <method> <path> <expected-status> [token] [extra-header]
expect() {
  local method="$1" path="$2" expected="$3" token="${4:-}" extra="${5:-}"
  local args=(
    -s -o /tmp/smoke_auth_body.json -w '%{http_code}'
    -X "$method" "$BASE_URL$path"
    -H 'Content-Type: application/json'
  )
  [[ -n "$token" ]] && args+=(-H "Authorization: Bearer $token")
  [[ -n "$extra" ]] && args+=(-H "$extra")

  local status
  status="$(curl "${args[@]}")"
  if [[ "$status" == "$expected" ]]; then
    printf '  ok   %-6s %-46s -> %s\n' "$method" "$path" "$status"
  else
    printf '  FAIL %-6s %-46s -> %s (expected %s)\n' "$method" "$path" "$status" "$expected"
    echo "  body: $(cat /tmp/smoke_auth_body.json)"
    exit 1
  fi
}

login() {
  local username="$1" password="$2"
  curl -s -X POST "$BASE_URL/api/auth/login" \
    -H 'Content-Type: application/json' \
    -d "{\"username\":\"$username\",\"password\":\"$password\"}"
}

say "1/6 public endpoints"
expect GET /health 200
expect GET /api 200

say "2/6 protected endpoints without a token (expect 401)"
expect GET /api/v1/inventory 401
expect GET /api/modules/hrm/leave-types 401
expect GET /api/auth/me 401

say "3/6 login against the users table (PBKDF2)"
BAD_STATUS="$(curl -s -o /tmp/smoke_auth_body.json -w '%{http_code}' -X POST "$BASE_URL/api/auth/login" \
  -H 'Content-Type: application/json' -d '{"username":"admin","password":"wrong-password"}')"
if [[ "$BAD_STATUS" != "401" ]]; then
  echo "  FAIL wrong password returned $BAD_STATUS (expected 401)"
  exit 1
fi
echo "  ok   wrong password -> 401"

ADMIN_BODY="$(login admin admin123)"
ADMIN_TOKEN="$(echo "$ADMIN_BODY" | jq -r .token)"
echo "  ok   admin login -> role=$(echo "$ADMIN_BODY" | jq -r .role) modules=$(echo "$ADMIN_BODY" | jq -c .modules)"

INV_BODY="$(login inv_mgr inv123)"
INV_TOKEN="$(echo "$INV_BODY" | jq -r .token)"

READ_BODY="$(login readonly read123)"
READ_TOKEN="$(echo "$READ_BODY" | jq -r .token)"

say "4/6 module guard (inv_mgr has no hrm module -> 403)"
expect GET /api/modules/hrm/leave-types 403 "$INV_TOKEN"
expect GET /api/v1/inventory 200 "$INV_TOKEN"

say "5/6 readonly can GET but not POST"
expect GET /api/v1/inventory 200 "$READ_TOKEN"
expect POST /api/v1/inventory/adjust 403 "$READ_TOKEN"

say "6/6 admin acting on behalf of an employee (X-Employee-Id)"
expect GET /api/modules/hrm/leave-balances 200 "$ADMIN_TOKEN" "X-Employee-Id: $EMP_001"

say "ALL AUTH SMOKE CHECKS PASSED"
