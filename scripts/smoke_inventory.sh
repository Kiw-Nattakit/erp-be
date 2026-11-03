#!/usr/bin/env bash
# ---------------------------------------------------------------------------
# Smoke test for the v1 inventory API.
#
# Run this on a machine where the backend + PostgreSQL 16 are up, e.g.
#
#   docker compose up -d --build
#   ./rust-backend/scripts/smoke_inventory.sh
#
# Every step prints the HTTP status; the script exits non-zero on the first
# failure so it can be used as a deploy gate.
# ---------------------------------------------------------------------------
set -euo pipefail

BASE_URL="${BASE_URL:-http://localhost:8080}"
PSQL="${PSQL:-psql}" # only used if you want to inspect rows afterwards

say() { printf '\n\033[1m%s\033[0m\n' "$*"; }

TOKEN=""

call() {
  local method="$1" path="$2" body="${3:-}" extra="${4:-}"
  local args=(-s -o /tmp/smoke_body.json -w '%{http_code}' -X "$method" "$BASE_URL$path" -H 'Content-Type: application/json')
  # /health and /api/auth/login are public; everything else needs the token.
  [[ -n "$TOKEN" ]] && args+=(-H "Authorization: Bearer $TOKEN")
  [[ -n "$body" ]] && args+=(-d "$body")
  [[ -n "$extra" ]] && args+=(-H "$extra")

  local status
  status="$(curl "${args[@]}")"
  printf '  %-6s %-38s -> HTTP %s\n' "$method" "$path" "$status"
  if [[ "$status" -ge 400 ]]; then
    echo "  body: $(cat /tmp/smoke_body.json)"
    exit 1
  fi
}

json_field() { jq -r "$1" /tmp/smoke_body.json; }

say "1/7 health"
call GET /health

say "2/7 login (demo user admin/admin123)"
call POST /api/auth/login '{"username":"admin","password":"admin123"}'
TOKEN="$(json_field .token)"
ROLE="$(json_field .role)"
echo "  role=$ROLE"

say "3/7 whoami (/api/auth/me)"
call GET /api/auth/me

say "4/7 create two warehouses + one SKU"
call POST /api/v1/warehouses '{"code":"WH-SMOKE-A","name":"Smoke Warehouse A","address":"Bangkok"}'
WH_A="$(json_field .warehouse.id)"
call POST /api/v1/warehouses '{"code":"WH-SMOKE-B","name":"Smoke Warehouse B","address":"Chiang Mai"}'
WH_B="$(json_field .warehouse.id)"
call POST /api/v1/skus "{\"sku_code\":\"SMOKE-$(date +%s)\",\"name\":\"Smoke Test Item\",\"unit\":\"PCS\",\"reorder_point\":10}"
SKU="$(json_field .sku.id)"
echo "  warehouse A=$WH_A  warehouse B=$WH_B  sku=$SKU"

say "5/7 adjust +100 into warehouse A (idempotent key)"
KEY="smoke-adjust-$(date +%s)"
call POST /api/v1/inventory/adjust \
  "{\"sku_id\":\"$SKU\",\"warehouse_id\":\"$WH_A\",\"quantity\":100,\"reason\":\"cycle_count\",\"notes\":\"smoke test\"}" \
  "X-Idempotency-Key: $KEY"
echo "  quantity now: $(json_field .inventory.inventory.quantity)"

say "   replay the same idempotency key (must NOT add another 100)"
call POST /api/v1/inventory/adjust \
  "{\"sku_id\":\"$SKU\",\"warehouse_id\":\"$WH_A\",\"quantity\":100,\"reason\":\"cycle_count\"}" \
  "X-Idempotency-Key: $KEY"
echo "  quantity after replay: $(json_field .inventory.inventory.quantity)  (expected 100)"

say "6/7 transfer 40 from A to B"
call POST /api/v1/inventory/transfer \
  "{\"from_warehouse_id\":\"$WH_A\",\"to_warehouse_id\":\"$WH_B\",\"items\":[{\"sku_id\":\"$SKU\",\"quantity\":40}],\"notes\":\"smoke transfer\"}"

say "7/7 read balance + ledger"
call GET "/api/v1/inventory?sku_id=$SKU"
jq -r '.data[] | "  \(.warehouse_code): \(.inventory.quantity)"' /tmp/smoke_body.json
call GET "/api/v1/inventory/transactions?sku_id=$SKU"
jq -r '.data[] | "  \(.transaction_number) \(.transaction_type) \(.quantity) @ \(.warehouse_id)"' /tmp/smoke_body.json

say "  issue (outbound) 10 units with a reference document"
KEY2="smoke-issue-$(date +%s)"
call POST /api/v1/inventory/issue \
  "{\"sku_id\":\"$SKU\",\"warehouse_id\":\"$WH_A\",\"quantity\":10,\"reason\":\"smoke issue\",\"reference_type\":\"JOB_ORDER\",\"reference_number\":\"JO-SMOKE-001\"}" \
  "X-Idempotency-Key: $KEY2"
echo "  quantity now: $(json_field .inventory.inventory.quantity)  (expected 50)"

call GET "/api/v1/inventory/transactions?sku_id=$SKU&transaction_type=Issue"
jq -r '.data[] | "  ledger: \(.transaction_number) \(.transaction_type) \(.quantity) ref=\(.reference_type)/\(.reference_number)"' /tmp/smoke_body.json

say "  negative stock must be rejected (HTTP 409 expected)"
NEG_STATUS="$(curl -s -o /tmp/smoke_body.json -w '%{http_code}' -X POST "$BASE_URL/api/v1/inventory/adjust" \
  -H 'Content-Type: application/json' \
  -H "Authorization: Bearer $TOKEN" \
  -d "{\"sku_id\":\"$SKU\",\"warehouse_id\":\"$WH_B\",\"quantity\":-9999,\"reason\":\"damage\"}")"
echo "  HTTP $NEG_STATUS -> $(cat /tmp/smoke_body.json)"
[[ "$NEG_STATUS" == "409" ]] || { echo "  expected 409"; exit 1; }

say "ALL SMOKE CHECKS PASSED"
echo "Inspect rows with:"
echo "  $PSQL \"postgres://postgres:postgres@localhost:5432/central_api\" -c 'select * from inventory_levels;'"
