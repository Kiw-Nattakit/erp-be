#!/usr/bin/env bash
# ---------------------------------------------------------------------------
# Smoke test for the Service Job Order v2 API (F1 + F2 reports + F3 materials)
#
# ครอบคลุม:
#   Group → Vessel → Project → Job (Working Tree), survey gate + waiver,
#   suspend ระดับเรือ, calendar/reschedule, process board stats,
#   รายงานผล (template + jsonb) และการเบิก/คืนวัสดุที่ตัดสต็อกจริง
#
# Run on a machine where the backend + PostgreSQL 16 are up:
#   docker compose up -d --build
#   psql "$DATABASE_URL" -f scripts/seed_demo.sql     # ต้องมี user admin
#   ./scripts/smoke_service_job.sh
#
# exits non-zero on the first failed expectation (ใช้เป็น deploy gate ได้)
# ---------------------------------------------------------------------------
set -euo pipefail

BASE_URL="${BASE_URL:-http://localhost:8080}"
STAMP="$(date +%s)"
TOKEN=""

say() { printf '\n\033[1m%s\033[0m\n' "$*"; }

# call METHOD PATH [BODY] [EXTRA_HEADER...] -> prints status, body in /tmp/sj_body.json
call() {
  local method="$1" path="$2" body="${3:-}" extra="${4:-}"
  local args=(-s -o /tmp/sj_body.json -w '%{http_code}' -X "$method" "$BASE_URL$path")
  [[ -n "$TOKEN" ]] && args+=(-H "Authorization: Bearer $TOKEN")
  [[ -n "$body" ]] && args+=(-H 'Content-Type: application/json' -d "$body")
  [[ -n "$extra" ]] && args+=(-H "$extra")

  local status
  status="$(curl "${args[@]}")"
  printf '  %-6s %-46s -> HTTP %s\n' "$method" "${path:0:46}" "$status" >&2
  echo "$status"
}

# expect EXPECTED_STATUS METHOD PATH [BODY] [EXTRA_HEADER...]
expect() {
  local want="$1"; shift
  local status
  status="$(call "$@")"
  if [[ "$status" != "$want" ]]; then
    echo "  ✗ expected HTTP $want, got $status"
    echo "  body: $(cat /tmp/sj_body.json)"
    exit 1
  fi
}

jf() { jq -r "$1" /tmp/sj_body.json; }

say "1/14 health"
expect 200 GET /health

say "2/14 login (admin/admin123 จาก seed_demo.sql)"
expect 200 POST /api/auth/login '{"username":"admin","password":"admin123"}'
TOKEN="$(jf .token)"
echo "  role=$(jf .role)"

say "3/14 report templates (5 ชุดเดิมจาก CI3)"
expect 200 GET /api/v1/report-templates
echo "  templates: $(jf '[.[].key] | join(", ")')"
[[ "$(jf 'length')" -ge 5 ]] || { echo "  ✗ ต้องมีอย่างน้อย 5 template"; exit 1; }

say "4/14 Working Tree: group → vessel → project"
expect 201 POST /api/v1/groups "{\"code\":\"SMK$STAMP\",\"name\":\"Smoke Fleet $STAMP\",\"kind\":\"fleet\"}"
GROUP="$(jf .id)"
expect 201 POST "/api/v1/groups/$GROUP/vessels" \
  "{\"code\":\"SMKV$STAMP\",\"name\":\"SMOKE VESSEL $STAMP\",\"survey_required\":true}"
VESSEL="$(jf .id)"
expect 201 POST "/api/v1/vessels/$VESSEL/projects" \
  "{\"code\":\"SET-$STAMP-1\",\"agreement_start\":\"2025-01-01\",\"agreement_end\":\"2027-12-31\"}"
PROJECT="$(jf .id)"
echo "  group=$GROUP vessel=$VESSEL project=$PROJECT"

say "5/14 สร้างใบงาน installation (job_no รันอัตโนมัติ)"
expect 201 POST "/api/v1/vessels/$VESSEL/job-orders" \
  "{\"project_id\":\"$PROJECT\",\"work_type\":\"installation\",\"description\":\"smoke install\",\"due_date\":\"$(date +%F)\",\"products\":[\"CCTV\"]}"
JOB="$(jf .id)"
JOB_NO="$(jf .job_no)"
echo "  job=$JOB job_no=$JOB_NO status=$(jf .status)"
[[ "$JOB_NO" =~ ^[0-9]{6}$ ]] || { echo "  ✗ job_no ต้องเป็น YY+4 หลัก"; exit 1; }

say "6/14 อนุมัติ 2 ขั้น + survey gate (ต้องโดนบล็อกที่ approve)"
expect 200 POST "/api/v1/job-orders/$JOB/submit"
expect 200 POST "/api/v1/job-orders/$JOB/verify"
expect 409 POST "/api/v1/job-orders/$JOB/approve"
echo "  code=$(jf .code) (คาดว่า SURVEY_REQUIRED)"
expect 201 POST "/api/v1/job-orders/$JOB/waivers" \
  '{"rule":"installation_requires_survey","reason":"ลูกค้ายืนยันให้ติดตั้งก่อน survey"}'
expect 200 POST "/api/v1/job-orders/$JOB/approve"
echo "  status=$(jf .status) (คาดว่า wait)"

say "7/14 Calendar: เลื่อนนัด (PUT /:id/schedule)"
expect 200 PUT "/api/v1/job-orders/$JOB/schedule" \
  "{\"due_date\":\"$(date +%F)\",\"end_date\":\"$(date +%F)\",\"override_suspension\":true}"
expect 200 GET "/api/v1/job-orders/calendar?from=$(date +%F)&to=$(date +%F)&vessel_id=$VESSEL"
echo "  events=$(jf 'length')"

say "8/14 Process board stats + Working Tree"
expect 200 GET "/api/v1/job-orders/stats?vessel_id=$VESSEL"
echo "  wait=$(jf .wait) completed=$(jf .completed)"
expect 200 GET "/api/v1/job-orders/tree?q=SMOKE%20VESSEL"
echo "  groups=$(jf 'length') (ค้นด้วยชื่อเรือต้องเจอ 1 กิ่ง)"
[[ "$(jf 'length')" -ge 1 ]] || { echo "  ✗ tree search ไม่เจอ vessel"; exit 1; }

say "9/14 F3: เตรียมสต็อก (warehouse + sku + รับเข้า)"
expect 201 POST /api/v1/warehouses "{\"code\":\"WH-SJ-$STAMP\",\"name\":\"Smoke SJ $STAMP\",\"address\":\"Bangkok\"}"
WH="$(jf .warehouse.id)"
expect 201 POST /api/v1/skus "{\"sku_code\":\"SJ-$STAMP\",\"name\":\"Smoke Part $STAMP\",\"unit\":\"PCS\",\"reorder_point\":1}"
SKU="$(jf .sku.id)"
expect 200 POST /api/v1/inventory/adjust \
  "{\"sku_id\":\"$SKU\",\"warehouse_id\":\"$WH\",\"quantity\":20,\"reason\":\"smoke receipt\"}"
echo "  warehouse=$WH sku=$SKU stock=20"

say "10/14 F3: เบิกวัสดุผูกใบงาน (ตัดสต็อกจริง + ledger อ้าง SERVICE_JOB)"
expect 201 POST "/api/v1/job-orders/$JOB/materials" \
  "{\"warehouse_id\":\"$WH\",\"items\":[{\"sku_id\":\"$SKU\",\"quantity\":3}],\"reason\":\"smoke issue\"}" \
  "Idempotency-Key: sj-issue-$STAMP"
echo "  issued_total=$(jf .issued_total) net=$(jf .net_total)"
expect 201 POST "/api/v1/job-orders/$JOB/materials/returns" \
  "{\"warehouse_id\":\"$WH\",\"items\":[{\"sku_id\":\"$SKU\",\"quantity\":1}],\"reason\":\"smoke return\"}" \
  "Idempotency-Key: sj-return-$STAMP"
echo "  returned_total=$(jf .returned_total) net=$(jf .net_total)"
awk -v v="$(jf .net_total)" 'BEGIN{exit !(v==2)}' || { echo "  ✗ net_total ต้องเป็น 2"; exit 1; }

say "11/14 F2: รายงานผล — กรอกไม่ครบต้องโดน 422 ตอน submit"
expect 200 PUT "/api/v1/job-orders/$JOB/report" \
  '{"template_key":"cctv","header":{"nvr_ip":"10.0.0.9"},"answers":{"1.1.1":"pass"}}'
echo "  status=$(jf .status) (คาดว่า draft)"
expect 422 POST "/api/v1/job-orders/$JOB/report/submit" '{}'
echo "  code=$(jf .code)"
# ค่าที่ไม่อยู่ในชุดที่อนุญาต (pass|fail) → 400
expect 400 PUT "/api/v1/job-orders/$JOB/report" \
  '{"template_key":"cctv","answers":{"1.1.1":"maybe"}}'
echo "  code=$(jf .code)"

say "12/14 F2: กรอกครบ + แนบไฟล์ + ยังไม่ submit → ปิดงานไม่ได้"
expect 200 PUT "/api/v1/job-orders/$JOB/report" \
  '{"template_key":"cctv","header":{"ves_location":"Bridge Deck","nvr_ip":"10.0.0.9"},
    "answers":{"1.1.1":"pass","1.1.2":"pass","1.1.3":"green","1.1.4":"checked","1.1.5":"pass"},
    "customer_remark":"เรียบร้อย","customer_comment":"ok"}'
printf '%%PDF-1.4\nsmoke report\n' > /tmp/sj_report.pdf
UP_STATUS="$(curl -s -o /tmp/sj_body.json -w '%{http_code}' -X POST \
  "$BASE_URL/api/v1/job-orders/$JOB/attachments" \
  -H "Authorization: Bearer $TOKEN" \
  -F 'kind=report' -F 'file=@/tmp/sj_report.pdf;filename=report.pdf')"
printf '  %-6s %-46s -> HTTP %s\n' POST "/job-orders/:id/attachments" "$UP_STATUS" >&2
[[ "$UP_STATUS" == "201" ]] || { echo "  body: $(cat /tmp/sj_body.json)"; exit 1; }
expect 422 POST "/api/v1/job-orders/$JOB/complete"
echo "  code=$(jf .code) (คาดว่า REPORT_INCOMPLETE เพราะรายงานยัง draft)"

say "13/14 F2: submit รายงาน → ปิดงานได้"
expect 200 POST "/api/v1/job-orders/$JOB/report/submit" '{"signed_by":"คุณกัปตัน (smoke)"}'
echo "  report status=$(jf .status) signed_by=$(jf .signed_by)"
expect 200 POST "/api/v1/job-orders/$JOB/complete"
echo "  job status=$(jf .status) attachments=$(jf .attachment_count)"

say "14/14 report+materials อยู่ใน detail, suspend ระดับเรือบล็อกงานใหม่"
expect 200 GET "/api/v1/job-orders/$JOB"
echo "  report=$(jf '.report.status') materials_net=$(jf '.materials.net_total') history=$(jf '.history | length')"
[[ "$(jf '.report.status')" == "submitted" ]] || { echo "  ✗ report ต้อง submitted"; exit 1; }

expect 201 POST "/api/v1/vessels/$VESSEL/suspensions" \
  "{\"from_date\":\"$(date +%F)\",\"reason\":\"smoke suspend\"}"
expect 409 POST "/api/v1/vessels/$VESSEL/job-orders" \
  "{\"project_id\":\"$PROJECT\",\"work_type\":\"corrective_maintenance\",\"due_date\":\"$(date +%F)\"}"
echo "  code=$(jf .code) (คาดว่า VESSEL_SUSPENDED)"
expect 201 POST "/api/v1/vessels/$VESSEL/job-orders" \
  "{\"project_id\":\"$PROJECT\",\"work_type\":\"corrective_maintenance\",\"due_date\":\"$(date +%F)\",\"override_suspension\":true}"
echo "  override ผ่าน → status=$(jf .status)"

say "ALL SERVICE JOB SMOKE CHECKS PASSED"
