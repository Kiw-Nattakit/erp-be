#!/usr/bin/env bash
# ---------------------------------------------------------------------------
# Smoke test for the Service Job Order v2 API (F1 + F2 reports + F3 materials + F4)
#
# ครอบคลุม:
#   Group → Vessel → Project → Job (Working Tree), survey gate + waiver,
#   suspend ระดับเรือ, calendar/reschedule, process board stats,
#   รายงานผล (template + jsonb) และการเบิก/คืนวัสดุที่ตัดสต็อกจริง
#   + F4: ราคามาตรฐาน SKU → ต้นทุนวัสดุ, ทะเบียนอุปกรณ์บนเรือ,
#     recurrence (ปิดงานแล้วสร้างแผนรอบถัดไป) และกล่องแจ้งเตือน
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

jf() { jq -r "$@" /tmp/sj_body.json; }

say "1/19 health"
expect 200 GET /health

say "2/19 login (admin/admin123 จาก seed_demo.sql)"
expect 200 POST /api/auth/login '{"username":"admin","password":"admin123"}'
TOKEN="$(jf .token)"
echo "  role=$(jf .role)"

say "3/19 report templates (5 ชุดเดิมจาก CI3)"
expect 200 GET /api/v1/report-templates
echo "  templates: $(jf '[.[].key] | join(", ")')"
[[ "$(jf 'length')" -ge 5 ]] || { echo "  ✗ ต้องมีอย่างน้อย 5 template"; exit 1; }

say "4/19 Working Tree: group → company → vessel → project"
expect 201 POST /api/v1/groups "{\"code\":\"SMK$STAMP\",\"name\":\"Smoke Fleet $STAMP\",\"kind\":\"fleet\"}"
GROUP="$(jf .id)"
expect 201 POST "/api/v1/groups/$GROUP/companies" \
  "{\"code\":\"SMKC$STAMP\",\"name\":\"Smoke Marine $STAMP\",\"tel\":\"02-000-0000\"}"
COMPANY="$(jf .id)"
expect 201 POST "/api/v1/companies/$COMPANY/vessels" \
  "{\"code\":\"SMKV$STAMP\",\"name\":\"SMOKE VESSEL $STAMP\",\"survey_required\":true}"
VESSEL="$(jf .id)"
expect 201 POST "/api/v1/vessels/$VESSEL/projects" \
  "{\"code\":\"SET-$STAMP-1\",\"agreement_start\":\"2025-01-01\",\"agreement_end\":\"2027-12-31\"}"
PROJECT="$(jf .id)"
echo "  group=$GROUP company=$COMPANY vessel=$VESSEL project=$PROJECT"

say "5/19 ผู้ติดต่อบนเรือ (ของเดิม con_name/tel/email 69/69 ใบ)"
expect 201 POST "/api/v1/vessels/$VESSEL/contacts" \
  '{"name":"คุณกัปตันสมชาย","tel":"081-000-0000","email":"master@smoke.test","is_primary":true}'
CONTACT="$(jf .id)"
expect 200 GET "/api/v1/vessels/$VESSEL/contacts"
echo "  contacts=$(jf 'length') primary=$(jf '.[0].is_primary')"

say "6/19 สร้างใบงานพร้อมรายละเอียดครบ (remark/port/contact/equipment/documents)"
expect 201 POST "/api/v1/vessels/$VESSEL/job-orders" \
  "{\"project_id\":\"$PROJECT\",\"work_type\":\"installation\",\"description\":\"smoke install\",
    \"remark\":\"ลูกค้าขอเข้าหน้างานก่อน 09:00\",
    \"port_name\":\"PSB Jetty\",\"port_province\":\"Songkhla\",
    \"contact_id\":\"$CONTACT\",
    \"due_date\":\"$(date +%F)\",\"products\":[\"CCTV\"],
    \"equipment\":[{\"code\":\"03-01-0002\",\"name\":\"NVR HIK DS-7604\",\"serial_number\":\"D04974375\",\"quantity\":1,\"action\":\"install\"}],
    \"documents\":[{\"kind\":\"quotation\",\"number\":\"QT-SMOKE-001\"}]}"
JOB="$(jf .id)"
JOB_NO="$(jf .job_no)"
echo "  job=$JOB job_no=$JOB_NO port=$(jf .port_name)/$(jf .port_province) contact=$(jf .contact.name)"
echo "  equipment=$(jf '.equipment|length') documents=$(jf '.documents|length') remark=$(jf .remark)"
[[ "$JOB_NO" =~ ^[0-9]{6}$ ]] || { echo "  ✗ job_no ต้องเป็น YY+4 หลัก"; exit 1; }
[[ "$(jf '.equipment|length')" -ge 1 ]] || { echo "  ✗ ต้องมีอุปกรณ์ตอนสร้าง"; exit 1; }
[[ "$(jf '.documents|length')" -ge 1 ]] || { echo "  ✗ ต้องมีเอกสารตอนสร้าง"; exit 1; }
[[ "$(jf '.contact.id')" == "$CONTACT" ]] || { echo "  ✗ contact ไม่ถูกบันทึก"; exit 1; }

say "6b/19 เพิ่ม/ลบอุปกรณ์และเอกสารภายหลัง (POST/DELETE)"
expect 201 POST "/api/v1/job-orders/$JOB/equipment" \
  '{"name":"Network Camera DS-2CD2021G1-I","serial_number":"D52433149","quantity":2,"action":"install"}'
EQ="$(jf '.equipment[-1].id')"
expect 200 DELETE "/api/v1/job-orders/$JOB/equipment/$EQ"
echo "  equipment=$(jf '.equipment|length') หลังลบ"
expect 201 POST "/api/v1/job-orders/$JOB/documents" '{"kind":"po","number":"PO-SMOKE-001"}'
DOC="$(jf '.documents[-1].id')"
expect 200 DELETE "/api/v1/job-orders/$JOB/documents/$DOC"
echo "  documents=$(jf '.documents|length') หลังลบ"
expect 400 POST "/api/v1/job-orders/$JOB/equipment" '{"name":"   ","quantity":1}'
echo "  validation: $(jf .code)"

say "7/19 อนุมัติ 2 ขั้น + survey gate (ต้องโดนบล็อกที่ approve)"
expect 200 POST "/api/v1/job-orders/$JOB/submit"
expect 200 POST "/api/v1/job-orders/$JOB/verify"
expect 409 POST "/api/v1/job-orders/$JOB/approve"
echo "  code=$(jf .code) (คาดว่า SURVEY_REQUIRED)"
expect 201 POST "/api/v1/job-orders/$JOB/waivers" \
  '{"rule":"installation_requires_survey","reason":"ลูกค้ายืนยันให้ติดตั้งก่อน survey"}'
expect 200 POST "/api/v1/job-orders/$JOB/approve"
echo "  status=$(jf .status) (คาดว่า wait)"

say "8/19 Calendar: เลื่อนนัด (PUT /:id/schedule)"
expect 200 PUT "/api/v1/job-orders/$JOB/schedule" \
  "{\"due_date\":\"$(date +%F)\",\"end_date\":\"$(date +%F)\",\"override_suspension\":true}"
expect 200 GET "/api/v1/job-orders/calendar?from=$(date +%F)&to=$(date +%F)&vessel_id=$VESSEL"
echo "  events=$(jf 'length')"

say "9/19 Process board stats + Working Tree"
expect 200 GET "/api/v1/job-orders/stats?vessel_id=$VESSEL"
echo "  wait=$(jf .wait) completed=$(jf .completed)"
expect 200 GET "/api/v1/job-orders/tree?q=SMOKE%20VESSEL"
echo "  groups=$(jf 'length') (ค้นด้วยชื่อเรือต้องเจอ 1 กิ่ง)"
[[ "$(jf 'length')" -ge 1 ]] || { echo "  ✗ tree search ไม่เจอ vessel"; exit 1; }

say "10/19 F3: เตรียมสต็อก (warehouse + sku + รับเข้า)"
expect 201 POST /api/v1/warehouses "{\"code\":\"WH-SJ-$STAMP\",\"name\":\"Smoke SJ $STAMP\",\"address\":\"Bangkok\"}"
WH="$(jf .warehouse.id)"
expect 201 POST /api/v1/skus "{\"sku_code\":\"SJ-$STAMP\",\"name\":\"Smoke Part $STAMP\",\"unit\":\"PCS\",\"reorder_point\":1}"
SKU="$(jf .sku.id)"
expect 200 POST /api/v1/inventory/adjust \
  "{\"sku_id\":\"$SKU\",\"warehouse_id\":\"$WH\",\"quantity\":20,\"reason\":\"smoke receipt\"}"
echo "  warehouse=$WH sku=$SKU stock=20"

say "10b/19 F4: ตั้งราคามาตรฐาน SKU (sku-costs) → snapshot ตอนเบิก"
expect 200 PUT "/api/v1/inventory/sku-costs/$SKU" '{"standard_cost":12.5}'
echo "  standard_cost=$(jf .standard_cost) sku=$(jf .sku_code)"
[[ "$(jf .standard_cost)" == "12.5" ]] || { echo "  ✗ ตั้งราคาไม่สำเร็จ"; exit 1; }
expect 200 GET "/api/v1/inventory/sku-costs?q=SJ-$STAMP"
echo "  ราคาที่เห็นในลิสต์=$(jf '.[0].standard_cost')"
expect 400 PUT "/api/v1/inventory/sku-costs/$SKU" '{"standard_cost":-1}'
echo "  validation: $(jf .code)"

say "11/19 F3: เบิกวัสดุผูกใบงาน (ตัดสต็อกจริง + ledger อ้าง SERVICE_JOB)"
expect 201 POST "/api/v1/job-orders/$JOB/materials" \
  "{\"warehouse_id\":\"$WH\",\"items\":[{\"sku_id\":\"$SKU\",\"quantity\":3}],\"reason\":\"smoke issue\"}" \
  "Idempotency-Key: sj-issue-$STAMP"
echo "  issued_total=$(jf .issued_total) net=$(jf .net_total)"
expect 201 POST "/api/v1/job-orders/$JOB/materials/returns" \
  "{\"warehouse_id\":\"$WH\",\"items\":[{\"sku_id\":\"$SKU\",\"quantity\":1}],\"reason\":\"smoke return\"}" \
  "Idempotency-Key: sj-return-$STAMP"
echo "  returned_total=$(jf .returned_total) net=$(jf .net_total) net_cost=$(jf .net_cost)"
awk -v v="$(jf .net_total)" 'BEGIN{exit !(v==2)}' || { echo "  ✗ net_total ต้องเป็น 2"; exit 1; }
# 2 ชิ้น × 12.5 บาท (ราคา snapshot ตอนเบิก) = 25
awk -v v="$(jf .net_cost)" 'BEGIN{exit !(v==25)}' || { echo "  ✗ net_cost ต้องเป็น 25"; exit 1; }

say "12/19 F2: รายงานผล — กรอกไม่ครบต้องโดน 422 ตอน submit"
expect 200 PUT "/api/v1/job-orders/$JOB/report" \
  '{"template_key":"cctv","header":{"nvr_ip":"10.0.0.9"},"answers":{"1.1.1":"pass"}}'
echo "  status=$(jf .status) (คาดว่า draft)"
expect 422 POST "/api/v1/job-orders/$JOB/report/submit" '{}'
echo "  code=$(jf .code)"
# ค่าที่ไม่อยู่ในชุดที่อนุญาต (pass|fail) → 400
expect 400 PUT "/api/v1/job-orders/$JOB/report" \
  '{"template_key":"cctv","answers":{"1.1.1":"maybe"}}'
echo "  code=$(jf .code)"

say "13/19 F2: กรอกครบ + แนบไฟล์ + ยังไม่ submit → ปิดงานไม่ได้"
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

say "14/19 F2: submit รายงาน → ปิดงานได้"
expect 200 POST "/api/v1/job-orders/$JOB/report/submit" '{"signed_by":"คุณกัปตัน (smoke)"}'
echo "  report status=$(jf .status) signed_by=$(jf .signed_by)"
expect 200 POST "/api/v1/job-orders/$JOB/complete"
echo "  job status=$(jf .status) attachments=$(jf .attachment_count)"

say "15/19 report+materials อยู่ใน detail, suspend ระดับเรือบล็อกงานใหม่"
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

say "16/19 F4: ทะเบียนอุปกรณ์บนเรือ (เพิ่มด้วยมือ/ลิสต์/ลบ + validation)"
SERIAL="ANT-$STAMP"
expect 201 POST "/api/v1/vessels/$VESSEL/equipment" \
  "{\"name\":\"VSAT Antenna 1.2m\",\"serial_number\":\"$SERIAL\",\"quantity\":1,\"note\":\"smoke registry\"}"
VE="$(jf --arg s "$SERIAL" '[.[] | select(.serial_number==$s)][0].id')"
echo "  registered=$VE status=$(jf --arg s "$SERIAL" '[.[] | select(.serial_number==$s)][0].status')"
[[ -n "$VE" ]] || { echo "  ✗ ไม่พบอุปกรณ์ที่เพิ่งเพิ่ม"; exit 1; }
expect 200 GET "/api/v1/vessels/$VESSEL/equipment"
echo "  equipment_on_vessel=$(jf 'length')"
expect 400 POST "/api/v1/vessels/$VESSEL/equipment" '{"name":"   "}'
echo "  validation: $(jf .code)"
expect 204 DELETE "/api/v1/vessels/$VESSEL/equipment/$VE"

say "17/19 F4: recurrence — งาน PM รายเดือน (rule ผิดต้อง 400 + ปิดงานแล้วสร้างแผนรอบถัดไป)"
expect 400 POST "/api/v1/vessels/$VESSEL/job-orders" \
  "{\"project_id\":\"$PROJECT\",\"work_type\":\"preventive_maintenance\",\"recurrence_rule\":\"every_week\",\"override_suspension\":true}"
echo "  code=$(jf .code) (คาดว่า VALIDATION_ERROR)"
PM_SERIAL="PM-$STAMP"
expect 201 POST "/api/v1/vessels/$VESSEL/job-orders" \
  "{\"project_id\":\"$PROJECT\",\"work_type\":\"preventive_maintenance\",\"description\":\"smoke PM monthly\",
    \"due_date\":\"$(date +%F)\",\"recurrence_rule\":\"monthly\",\"recurrence_until\":\"$(date -d '+6 month' +%F)\",
    \"override_suspension\":true,\"products\":[\"CCTV\"],
    \"equipment\":[{\"name\":\"NVR PM unit\",\"serial_number\":\"$PM_SERIAL\",\"quantity\":1,\"action\":\"install\"}]}"
JOB2="$(jf .id)"
echo "  job=$JOB2 rule=$(jf .recurrence_rule) until=$(jf .recurrence_until)"
[[ "$(jf .recurrence_rule)" == "monthly" ]] || { echo "  ✗ ไม่ได้เก็บ recurrence_rule"; exit 1; }
expect 200 POST "/api/v1/job-orders/$JOB2/submit"
expect 200 POST "/api/v1/job-orders/$JOB2/verify"
expect 200 POST "/api/v1/job-orders/$JOB2/approve"
echo "  status=$(jf .status) (คาดว่า wait)"
expect 200 PUT "/api/v1/job-orders/$JOB2/report" \
  '{"template_key":"cctv","header":{"ves_location":"Bridge Deck","nvr_ip":"10.0.0.9"},
    "answers":{"1.1.1":"pass","1.1.2":"pass","1.1.3":"green","1.1.4":"checked","1.1.5":"pass"}}'
expect 200 POST "/api/v1/job-orders/$JOB2/report/submit" '{"signed_by":"คุณกัปตัน (smoke)"}'
PM_UP="$(curl -s -o /tmp/sj_body.json -w '%{http_code}' -X POST \
  "$BASE_URL/api/v1/job-orders/$JOB2/attachments" \
  -H "Authorization: Bearer $TOKEN" \
  -F 'kind=report' -F 'file=@/tmp/sj_report.pdf;filename=pm-report.pdf')"
printf '  %-6s %-46s -> HTTP %s\n' POST "/job-orders/:id/attachments" "$PM_UP" >&2
[[ "$PM_UP" == "201" ]] || { echo "  body: $(cat /tmp/sj_body.json)"; exit 1; }
expect 200 POST "/api/v1/job-orders/$JOB2/complete"
echo "  completed status=$(jf .status)"

say "18/19 F4: ปิดงานแล้ว — แผนรอบถัดไป (planned + recurrence_parent_id) + อุปกรณ์ขึ้นทะเบียนเรือ"
expect 200 GET "/api/v1/job-orders?project_id=$PROJECT&include_plans=true"
PLAN="$(jf '[.data[] | select(.status=="planned" and .recurrence_rule=="monthly")][0].id')"
echo "  plan รอบถัดไป=$PLAN"
[[ -n "$PLAN" && "$PLAN" != "null" ]] || { echo "  ✗ ไม่ได้สร้างแผนรอบถัดไป"; exit 1; }
expect 200 GET "/api/v1/job-orders/$PLAN"
echo "  plan_no=$(jf .plan_no) due=$(jf .due_date) parent=$(jf .recurrence_parent_id)"
[[ "$(jf .recurrence_parent_id)" == "$JOB2" ]] || { echo "  ✗ recurrence_parent_id ต้องชี้ไปที่ใบที่ปิด"; exit 1; }
expect 200 GET "/api/v1/vessels/$VESSEL/equipment"
echo "  auto-registered: $(jf --arg s "$PM_SERIAL" '[.[] | select(.serial_number==$s)][0].job_id')"
[[ "$(jf --arg s "$PM_SERIAL" '[.[] | select(.serial_number==$s and .status=="installed")] | length')" == "1" ]] \
  || { echo "  ✗ อุปกรณ์ที่ติดตั้งในใบงานต้องขึ้นทะเบียนเรืออัตโนมัติ"; exit 1; }

say "19/19 F4: กล่องแจ้งเตือนแยกตามผู้รับ (hrm_mgr เห็น, admin ผู้ทำรายการไม่เห็น)"
ADMIN_TOKEN="$TOKEN"
expect 200 POST /api/auth/login '{"username":"hrm_mgr","password":"hrm123"}'
TOKEN="$(jf .token)"
expect 200 GET "/api/v1/job-orders/notifications"
UNREAD="$(jf .unread)"
echo "  hrm_mgr unread=$UNREAD rows=$(jf '.data | length')"
[[ "$UNREAD" -ge 1 ]] || { echo "  ✗ hrm_mgr ต้องได้รับการแจ้งเตือน"; exit 1; }
NOTE="$(jf '.data[0].id')"
expect 204 POST "/api/v1/job-orders/notifications/$NOTE/read"
expect 200 GET "/api/v1/job-orders/notifications"
[[ "$(jf .unread)" == "$((UNREAD - 1))" ]] || { echo "  ✗ unread ต้องลดลง 1"; exit 1; }
echo "  unread หลังอ่าน=$(jf .unread)"
TOKEN="$ADMIN_TOKEN"
expect 200 GET "/api/v1/job-orders/notifications"
echo "  admin (ผู้ทำรายการ) unread=$(jf .unread) — ต้องเป็น 0"
[[ "$(jf .unread)" == "0" ]] || { echo "  ✗ แจ้งเตือนต้องไม่ไปถึงผู้ทำรายการคนอื่น"; exit 1; }

say "20/20 master data: จังหวัด/ท่าเรือ/ผลิตภัณฑ์/SN (Config)"
expect 201 POST /api/v1/provinces \
  "{\"code\":\"TS$STAMP\",\"name\":\"Smoke Province $STAMP\",\"region\":\"Test\"}"
PROVINCE="$(jf .id)"
expect 201 POST /api/v1/ports \
  "{\"code\":\"TP$STAMP\",\"name\":\"Smoke Port $STAMP\",\"province\":\"Songkhla\"}"
PORT="$(jf .id)"
expect 201 POST /api/v1/products \
  "{\"code\":\"SMOKE-$STAMP\",\"name\":\"Smoke Product $STAMP\"}"
PRODUCT="SMOKE-$STAMP"
expect 200 GET /api/v1/ports
expect 200 GET /api/v1/products
expect 200 GET /api/v1/contacts
expect 200 GET "/api/v1/skus?page=1&page_size=1"
SKU="$(jf '.data[0].id')"
expect 201 POST /api/v1/serials \
  "{\"sku_id\":\"$SKU\",\"serial_number\":\"SN-$STAMP\"}"
SERIAL="$(jf .id)"
echo "  serial status=$(jf .status) sku=$(jf .sku_code)"
[[ "$(jf .status)" == "in_stock" ]] || { echo "  ✗ SN ใหม่ต้องเริ่มที่ in_stock"; exit 1; }
expect 200 POST "/api/v1/serials/$SERIAL/return" '{}'
expect 204 DELETE "/api/v1/serials/$SERIAL"
expect 204 DELETE "/api/v1/ports/$PORT"
expect 204 DELETE "/api/v1/provinces/$PROVINCE"
expect 204 DELETE "/api/v1/products/$PRODUCT"
echo "  master data CRUD ok"

say "ALL SERVICE JOB SMOKE CHECKS PASSED"
