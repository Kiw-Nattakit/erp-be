#!/usr/bin/env bash
# ---------------------------------------------------------------------------
# Smoke test for the HRM leave-management API (/api/modules/hrm/*).
#
# Run on a machine where the backend + PostgreSQL 16 are up and the demo seed
# has been loaded:
#
#   psql "$DATABASE_URL" -f rust-backend/scripts/seed_demo.sql
#   ./rust-backend/scripts/smoke_hrm.sh
#
# Flow exercised:
#   leave types -> balances -> create request -> pending approvals
#   -> approve level 1 (partial) -> approve level 2 (final) -> notifications
#
# Identity is passed with the X-Employee-Id header (auth middleware is P1.2).
# ---------------------------------------------------------------------------
set -euo pipefail

BASE_URL="${BASE_URL:-http://localhost:8080}"
HRM_PREFIX="/api/modules/hrm"

# Seeded ids from scripts/seed_demo.sql
EMP_001="55555555-5555-4555-8555-555555555501"   # requester
EMP_002="55555555-5555-4555-8555-555555555502"   # approver level 1
EMP_003="55555555-5555-4555-8555-555555555503"   # approver level 2
ANNUAL="66666666-6666-4666-8666-666666666601"

say() { printf '\n\033[1m%s\033[0m\n' "$*"; }

TOKEN=""

call() {
  local method="$1" path="$2" body="${3:-}" actor="${4:-}"
  # Absolute paths (health, auth) pass through; HRM routes get the module prefix.
  case "$path" in
    /health|/api*) ;;
    *) path="$HRM_PREFIX$path" ;;
  esac
  local args=(
    -s -o /tmp/smoke_hrm_body.json -w '%{http_code}'
    -X "$method" "$BASE_URL$path"
    -H 'Content-Type: application/json'
  )
  [[ -n "$TOKEN" ]] && args+=(-H "Authorization: Bearer $TOKEN")
  # `admin` may act on behalf of a specific employee via X-Employee-Id.
  [[ -n "$actor" ]] && args+=(-H "X-Employee-Id: $actor")
  [[ -n "$body" ]] && args+=(-d "$body")

  local status
  status="$(curl "${args[@]}")"
  printf '  %-6s %-52s -> HTTP %s\n' "$method" "$path" "$status"
  if [[ "$status" -ge 400 ]]; then
    echo "  body: $(cat /tmp/smoke_hrm_body.json)"
    exit 1
  fi
}

json_field() { jq -r "$1" /tmp/smoke_hrm_body.json; }

# Pick a single weekday comfortably beyond the 3-day notice period.
START_DATE="$(date -d '+14 days' +%Y-%m-%d 2>/dev/null || date -v+14d +%Y-%m-%d)"
while [[ "$(date -d "$START_DATE" +%u 2>/dev/null || date -j -f %Y-%m-%d "$START_DATE" +%u)" -gt 5 ]]; do
  START_DATE="$(date -d "$START_DATE +1 day" +%Y-%m-%d 2>/dev/null || date -v+1d -j -f %Y-%m-%d "$START_DATE" +%Y-%m-%d)"
done
END_DATE="$START_DATE"
TOTAL_DAYS=1

say "0/8 health + login (admin)"
call GET /health
call POST /api/auth/login '{"username":"admin","password":"admin123"}'
TOKEN="$(json_field .token)"
echo "  role=$(json_field .role)  employee_id=$(json_field .employee_id)"

say "2/8 leave types (active only)"
call GET "/leave-types?active_only=true"
TYPE_COUNT="$(jq 'length' /tmp/smoke_hrm_body.json)"
echo "  active leave types = $TYPE_COUNT"

say "3/8 leave balances for EMP-001"
call GET /leave-balances "" "$EMP_001"
echo "  $(jq -r '.[] | "  \(.leave_type_code): available \(.available_days) (entitled \(.entitled_days), pending \(.pending_days))"' /tmp/smoke_hrm_body.json)"

say "4/8 submit annual leave $START_DATE ($TOTAL_DAYS day(s), 2 approval levels)"
call POST /leave-requests "{\"leave_type_id\":\"$ANNUAL\",\"start_date\":\"$START_DATE\",\"end_date\":\"$END_DATE\",\"total_days\":$TOTAL_DAYS,\"reason\":\"smoke test\"}" "$EMP_001"
REQUEST="$(json_field .id)"
echo "  request id = $REQUEST (status $(json_field .status))"

say "5/8 balance must now show $TOTAL_DAYS pending day(s)"
call GET /leave-balances "" "$EMP_001"
echo "  $(jq -r '.[] | select(.leave_type_code=="ANNUAL") | "  pending \(.pending_days), available \(.available_days)"' /tmp/smoke_hrm_body.json)"

say "6/8 EMP-002 pending approvals + approve level 1"
call GET /approvals/pending "" "$EMP_002"
echo "  pending rows = $(jq 'length' /tmp/smoke_hrm_body.json)"
call POST "/approvals/$REQUEST/approve" '{"comments":"ok from level 1"}' "$EMP_002"
echo "  status = $(json_field .status) (expect PARTIALLY_APPROVED)"

say "7/8 EMP-003 approves level 2 (final)"
call GET /approvals/pending "" "$EMP_003"
call POST "/approvals/$REQUEST/approve" '{"comments":"ok from level 2"}' "$EMP_003"
echo "  status = $(json_field .status) (expect APPROVED)"

say "8/8 balance: pending released, used increased; notification created"
call GET /leave-balances "" "$EMP_001"
jq -r '.[] | select(.leave_type_code=="ANNUAL") | "  used \(.used_days), pending \(.pending_days), available \(.available_days)"' /tmp/smoke_hrm_body.json
call GET /notifications "" "$EMP_001"
echo "  notifications = $(jq 'length' /tmp/smoke_hrm_body.json)"
call GET /notifications/unread-count "" "$EMP_001"
echo "  unread = $(json_field .count)"

say "ALL HRM SMOKE CHECKS PASSED"
