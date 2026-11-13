# MANUAL TEST FLOW — ทดสอบด้วยมือทีละขั้น (Job Order v2 · Inventory · Serial)

> เอกสารนี้เขียนเพื่อ **เดินทดสอบเองแล้วชี้ได้ว่าขั้นไหนผิด**
> ทุกขั้นระบุ: ทำอะไร → คาดว่าอะไร → ถ้าไม่ตรงแปลว่าอะไร
>
> - ทดสอบผ่าน UI หรือ `curl` ก็ได้ (คำสั่ง curl อยู่ใน [`scripts/smoke_service_job.sh`](../scripts/smoke_service_job.sh) ทุกขั้น)
> - ลำดับ section = ลำดับที่ต้องทำจริง (ทำข้ามขั้นจะติด FK/status)
> - §17 คือรายการที่ **รู้อยู่แล้วว่ายังไม่ทำ** — เจอแล้วไม่ต้องตกใจ ไม่ใช่บั๊กใหม่

---

## สารบัญ

| § | section | ตรงกับ smoke step |
|---|---|---|
| 1 | เตรียมสภาพแวดล้อม | 1 |
| 2 | Login & สิทธิ์ | 2 |
| 3 | Master data งานบริการ (จังหวัด/ท่าเรือ/ผลิตภัณฑ์/ผู้ติดต่อ) | 20 |
| 4 | Master data คลัง (คลัง/SKU/ราคา/Serial) | 10, 10b, 20 |
| 5 | Working Tree: Group → Company → Vessel → Project | 4, 9 |
| 6 | สร้างใบงาน (รายละเอียดครบตอนสร้าง) | 6, 6b |
| 7 | วงจรชีวิตใบงาน (state machine) | 7, 14 |
| 8 | ปฏิทิน / เลื่อนนัด | 8 |
| 9 | วัสดุ + ต้นทุน | 11 |
| 10 | รายงานผล + ไฟล์แนบ | 12, 13, 14 |
| 11 | Serial Number (รับของ → เบิก → ติดตั้ง → คืน → ตัดจำหน่าย) | ⚠️ ยังไม่มีใน smoke |
| 12 | ตัดจำหน่ายของในคลัง (write-off) | ⚠️ ยังไม่มีใน smoke |
| 13 | Recurrence (PM รายเดือน) | 17, 18 |
| 14 | ระงับบริการระดับเรือ (suspension) | 15 |
| 15 | แจ้งเตือน | 19 |
| 16 | ตารางสิทธิ์ 4 บัญชี | 19 (บางส่วน) |
| 17 | ช่องที่ยังไม่ทำ (คาดว่าจะไม่ผ่าน — ไม่ใช่บั๊กใหม่) | — |

---

## ภาพรวมระบบ (ใครเรียกใคร)

```
                    ┌──────────────────────────────────────────┐
   UI (React)  ───► │  API (Axum)  require_auth → require_module│
                    └───────┬──────────────────────┬───────────┘
                            │                      │
              ┌─────────────▼─────────┐   ┌────────▼─────────────┐
              │ service_job (job_order)│  │ inventory (inventory) │
              │  Group/Company/Vessel  │  │  levels + ledger      │
              │  Project/Job/Report    │  │  sku_serials          │
              │  Materials (เรียกคลัง) │──►  write-off / sku-cost  │
              └─────────────┬──────────┘   └───────────────────────┘
                            │ internal call (ไม่ผ่าน HTTP)
              ┌─────────────▼─────────┐   ┌───────────────────────┐
              │ purchase (purchase)    │  │ hrm (hrm)              │
              │  GR → serial_numbers   │  │  employees (อ่านชื่อ)  │
              │        │               │  │  notifications         │
              └────────┼───────────────┘  └───────────────────────┘
                       └──► เขียน sku_serials (status = in_stock)
```

**กติกาที่ต้องจำก่อนเริ่ม**

| กติกา | ผลถ้าฝ่าฝืน |
|---|---|
| ทุก endpoint ต้องมี `Authorization: Bearer <token>` (ยกเว้น `/health`, `/api/auth/login`) | `401 UNAUTHORIZED` |
| user ต้องมี module ของ path นั้น (หรือ role `admin`) | `403 MODULE_ACCESS_DENIED` |
| `readonly` อ่าน (GET) ได้ทุก module แต่เขียนไม่ได้ | `403` ตอน POST/PUT/DELETE |
| Serial Number = ข้อมูลของ **คลัง** (`module: inventory`) ไม่ใช่ job_order | `hrm_mgr` เรียก `/api/v1/serials` = `403` |

---

## §1 เตรียมสภาพแวดล้อม

```
┌──────────────┐   ┌────────────────────┐   ┌──────────────────┐
│ postgres:5433│◄──│ api :8080 (rust)   │◄──│ frontend :3000   │
│ central_api  │   │ migrations+seed    │   │ nginx + /api/    │
└──────────────┘   └────────────────────┘   └──────────────────┘
```

**1.1** สตาร์ททั้งระบบ

```bash
export JWT_SECRET=$(openssl rand -hex 32)     # ถ้าไม่ตั้ง API ไม่ start
docker compose up -d --build
curl -s localhost:8080/health                  # → 200
```

**1.2** seed ข้อมูลตัวอย่าง (ต้องรัน **หลัง** migration เท่านั้น — API รัน migration ตอน start)

```bash
psql "postgres://postgres:postgres@localhost:5433/central_api" -f rust-backend/scripts/seed_demo.sql
```

**1.3** ตรวจว่า seed เข้าครบ (สำคัญ: รอบ 21 เพิ่มชั้น Company — ถ้า seed เก่าจะ fail)

```bash
psql "$DATABASE_URL" -c "SELECT count(*) FROM service_companies;"   -- → 2
psql "$DATABASE_URL" -c "SELECT code, company_id IS NOT NULL FROM vessels;"  -- → 2 แถว, true
psql "$DATABASE_URL" -c "SELECT count(*) FROM service_ports;"        -- → 48
psql "$DATABASE_URL" -c "SELECT count(*) FROM service_products;"     -- → 35
psql "$DATABASE_URL" -c "SELECT status, count(*) FROM sku_serials GROUP BY 1;"  -- → in_stock 1, installed 1, damaged 1
```

> ❌ ถ้า seed error `null value in column "company_id"` = ยังใช้ seed เวอร์ชันเก่า (ก่อนรอบ 21)

---

## §2 Login & สิทธิ์

```
POST /api/auth/login  {username, password}
      │
      ├─ ok   → 200 { token, role, modules[], employee_id? }
      └─ ผิด → 401 INVALID_CREDENTIALS
```

**2.1** login 4 บัญชี (รหัสอยู่ใน [`PROCESS_FLOW.md` §3.5](PROCESS_FLOW.md))

| username | password | role | modules |
|---|---|---|---|
| `admin` | `admin123` | admin | ทั้งหมด |
| `inv_mgr` | `inv123` | manager | inventory, warehouse, sku |
| `hrm_mgr` | `hrm123` | manager | hrm, **job_order** |
| `readonly` | `read123` | readonly | — (อ่านได้) |

**2.2** ยืนยันตัวตน

```bash
TOKEN=$(curl -s -X POST localhost:8080/api/auth/login \
  -H 'Content-Type: application/json' \
  -d '{"username":"admin","password":"admin123"}' | jq -r .token)

curl -s localhost:8080/api/auth/me -H "Authorization: Bearer $TOKEN"    # → 200 ข้อมูลตัวเอง
```

**2.3** ทดสอบ guard (ทำก่อนอย่างอื่น จะได้รู้ว่า 403 คือเรื่องปกติของบัญชีนั้น)

| เรียกด้วย | endpoint | คาดว่า |
|---|---|---|
| ไม่มี token | `GET /api/v1/job-orders/tree` | `401` |
| `inv_mgr` | `GET /api/v1/job-orders/tree` | `403 MODULE_ACCESS_DENIED` |
| `inv_mgr` | `GET /api/v1/serials` | `200` (SN = ของคลัง) |
| `hrm_mgr` | `GET /api/v1/serials` | `403` |
| `hrm_mgr` | `GET /api/v1/job-orders/tree` | `200` |
| `readonly` | `GET /api/v1/job-orders/tree` | `200` |
| `readonly` | `POST /api/v1/groups` | `403` |
| `hrm_mgr` | `GET /api/users` | `403` (เฉพาะ admin) |

---

## §3 Master data งานบริการ (หน้า `/service-config`, module `job_order`)

```
จังหวัด (provinces) ──1:N──► ท่าเรือ (ports) ─┐
ผลิตภัณฑ์ (products) ────────────────────────┤
ผู้ติดต่อบนเรือ (vessel_contacts) ────────────┤──► ฟอร์มสร้างใบงาน (dropdown)
                                             ┘
```

**3.1** จังหวัด — `GET /api/v1/provinces` → `200`, ต้องเห็น 77 แถวจาก migration

**3.2** เพิ่มจังหวัด → ท่าเรือ

```bash
POST /api/v1/provinces {"code":"TS01","name":"Test Province","region":"Test"}   # → 201 { id }
POST /api/v1/ports     {"code":"TP01","name":"Test Port","province":"Songkhla"}  # → 201 { id }
GET  /api/v1/ports                                                               # → 200 (list)
PUT  /api/v1/ports/:id  {"name":"Test Port 2"}                                   # → 200
DELETE /api/v1/ports/:id                                                         # → 204
```

**3.3** ผลิตภัณฑ์ — `POST /api/v1/products {"code","name","category?}` → `201` · `DELETE /products/:code` → `204`

> ⚠️ ลบ code ที่ใบงานยังอ้างอยู่ = ยังทำได้ (ไม่มี guard) — ดู §17 ข้อ 3

**3.4** ผู้ติดต่อบนเรือ (ต้องมีเรือก่อน — ไป §5.2 แล้วกลับมา)

```bash
POST /api/v1/vessels/:id/contacts {"name","tel","email","is_primary":true}   # → 201
GET  /api/v1/vessels/:id/contacts                                            # → 200
GET  /api/v1/contacts?q=                                                     # → 200 (สรุป + บริบท เรือ/บริษัท/กลุ่ม)
```

**3.5** ตรวจความซ้ำ: `POST /api/v1/provinces` code เดิมอีกครั้ง → `409 DUPLICATE`

> 📌 **ทะเบียน Serial Number ไม่อยู่ในหน้านี้แล้ว** — ย้ายไป §4.4 (คลังสินค้า)

---

## §4 Master data คลัง (module `inventory` / `sku` / `warehouse`)

**4.1** คลังสินค้า — `POST /api/v1/warehouses {"code","name","address"}` → `201 { warehouse:{...} }`

**4.2** SKU — `POST /api/v1/skus {"sku_code","name","unit","reorder_point"}` → `201 { sku:{...} }`

**4.3** สต็อกตั้งต้น + ราคามาตรฐาน

```bash
POST /api/v1/inventory/adjust {"sku_id","warehouse_id","quantity":20,"reason":"initial"}   # → 200
PUT  /api/v1/inventory/sku-costs/:sku_id {"standard_cost":12.5}                            # → 200
PUT  /api/v1/inventory/sku-costs/:sku_id {"standard_cost":-1}                              # → 400
GET  /api/v1/inventory/sku-costs?q=                                                        # → 200
```

> ราคานี้จะถูก **snapshot** ลง ledger ตอนเบิก (§9) — แก้ราคาทีหลังไม่ย้อนหลัง

**4.4** Serial Numbers (แท็บ `คลังสินค้า → Serial Numbers`, module `inventory`)

```
สร้าง SN ──► in_stock ──assign──► issued ──► installed
                │                   │           │
                │                   │           └─ return ──► returned
                └─ write-off ──► damaged / expired
```

```bash
POST /api/v1/serials {"sku_id","serial_number":"SN-001","warehouse_id"}   # → 201 status=in_stock
GET  /api/v1/serials?status=in_stock                                       # → 200 (list)
PUT  /api/v1/serials/:id {"expires_at":"2026-12-31"}                       # → 200
POST /api/v1/serials/:id/assign {"vessel_id","job_id"?}                    # → 200 status=issued
POST /api/v1/serials/:id/return {"warehouse_id"?}                          # → 200 status=returned
POST /api/v1/serials/:id/write-off {"reason":"damaged|expired","notes"?}   # → 200 status=damaged/expired
DELETE /api/v1/serials/:id                                                 # → 204
GET  /api/v1/serials (ด้วย token ของ hrm_mgr)                              # → 403  ← ยืนยันข้อ §2.3
```

---

## §5 Working Tree: Group → Company → Vessel → Project

```
Group ──1:N──► Company ──1:N──► Vessel ──1:N──► Project ──1:N──► Job
  │                               │
  │                               ├──► vessel_contacts   (ผู้ติดต่อ)
  │                               ├──► vessel_equipment  (ทะเบียนอุปกรณ์บนเรือ)
  │                               └──► vessel_suspensions (ระงับบริการ)
  └── (ทุก Group มีบริษัทเริ่มต้น 1 บริษัทโดย migration)
```

**5.1** สร้าง Group — `POST /api/v1/groups {"code","name","kind":"fleet|customer"}` → `201`

**5.2** สร้าง Company ใต้ Group — `POST /api/v1/groups/:id/companies {"code","name","tel"}` → `201`
→ ตอนนี้กลับไปทำ §3.4 (ผู้ติดต่อ) ได้

**5.3** สร้าง Vessel ใต้ Company — `POST /api/v1/companies/:id/vessels {"code","name","survey_required":true}` → `201`

> ❗ `survey_required` ของ **เรือ** เป็นตัวตัดสินว่าใบ installation ต้องผ่าน survey ไหม (§7.3)
> ลำที่ตั้ง `survey_required: true` จะต้องมี survey ปิดแล้ว หรือยื่น waiver

**5.4** สร้าง Project ใต้ Vessel — `POST /api/v1/vessels/:id/projects {"code","agreement_start","agreement_end"}` → `201`

**5.5** ตรวจหน้าจอ/API ที่อ่านข้อมูลชุดนี้

| เรียก | คาดว่า |
|---|---|
| `GET /api/v1/job-orders/tree` | 200 — กิ่ง `Group ▸ Company ▸ Vessel ▸ Project ▸ Job` |
| `GET /api/v1/job-orders/tree?q=<ชื่อเรือ>` | 200 — เจอเฉพาะกิ่งที่ตรง |
| `GET /api/v1/job-orders/stats?vessel_id=` | 200 — `{all, planned, created, verify, approve, wait, completed, cancel}` |
| `GET /api/v1/job-orders/calendar?from=&to=&vessel_id=` | 200 — ต่อวัน: `{id, job_no, plan_no, is_plan, status, work_type, due_date, end_date, vessel_name, project_code, group_name}` (`is_plan=true` = ยังไม่มีเลขใบงาน) |

---

## §6 สร้างใบงาน (เก็บรายละเอียดครบตั้งแต่สร้าง)

```
POST /api/v1/vessels/:id/job-orders
   │
   ├─ vessel มีอยู่จริง?             ไม่มี → 404
   ├─ vessel ถูกระงับ? (ไม่ส่ง override_suspension) → 409 VESSEL_SUSPENDED
   ├─ work_type ถูกต้อง?  survey|installation|uninstall|preventive_maintenance|corrective_maintenance
   ├─ recurrence_rule ถูกต้อง?  monthly|quarterly|semiannual|annual
   ├─ ออกเลข job_no = YY + 4 หลัก (เช่น 250001)
   └─ 201 JobDetail (status = created)
```

**6.1** body ครบชุด (ทุกฟิลด์นี้เก็บได้ตอนสร้าง — ไม่ต้องมาแก้ทีหลัง)

```json
{
  "project_id": "<uuid>",
  "work_type": "installation",
  "description": "ติดตั้ง CCTV + VSAT",
  "remark": "ลูกค้าขอเข้าหน้างานก่อน 09:00",
  "port_name": "PSB Jetty",
  "port_province": "Songkhla",
  "contact_id": "<vessel_contacts.id>",
  "due_date": "2025-03-01",
  "products": ["CCTV", "VSAT"],
  "equipment": [
    {"code":"03-01-0002","name":"NVR HIK DS-7604","serial_number":"D04974375","quantity":1,"action":"install"}
  ],
  "documents": [{"kind":"quotation","number":"QT-250001-1"}]
}
```

**6.2** ตรวจผล — `201` และเช็คทีละข้อ

| ต้องเห็น | ใน response |
|---|---|
| เลขใบงานรัน 6 หลัก | `job_no` |
| สถานะเริ่มต้น | `status = "created"` |
| รายละเอียดครบ | `remark`, `port_name`, `port_province`, `contact.{name,tel}` |
| อุปกรณ์ | `equipment[]` (มี `serial_number`, `action`) |
| เอกสาร | `documents[]` |

**6.3** เพิ่ม/ลบอุปกรณ์และเอกสารภายหลัง

```bash
POST   /api/v1/job-orders/:id/equipment   {"name":"Camera","serial_number":"D52433149","quantity":2,"action":"install"}  # 201
DELETE /api/v1/job-orders/:id/equipment/:equipment_id                                                                    # 200
POST   /api/v1/job-orders/:id/documents   {"kind":"po","number":"PO-001"}                                                # 201
DELETE /api/v1/job-orders/:id/documents/:document_id                                                                     # 200
```

**6.4** validation ที่ต้องเด้ง

| ทำ | คาดว่า |
|---|---|
| `equipment {"name":"   "}` | `400 VALIDATION_ERROR` |
| `equipment {"action":"broken"}` | `400 VALIDATION_ERROR` |
| `documents {"kind":"invoice"}` | `400` (อนุญาตแค่ quotation/po/contract) |
| สร้างใบงานใต้เรือที่ถูกระงับ | `409 VESSEL_SUSPENDED` |
| สร้างซ้ำด้วย `override_suspension:true` | `201` ✅ |

---

## §7 วงจรชีวิตใบงาน (state machine)

```
                        ┌──────────────── return (ตีกลับ) ────────────────┐
                        ▼                                                 │
  planned ──convert──► created ──submit──► verify ──verify──► approve ──approve──► wait ──complete──► completed
                          │                  │                  │                   │
                          └──────────────────┴──────────────────┴───────────────────┴──cancel──► cancel
```

**Endpoint ต่อ action** (ทุกตัวตอบ `200` + JobDetail ยกเว้นที่ระบุ)

| action | endpoint | สถานะก่อน → หลัง | gate ที่อาจบล็อก |
|---|---|---|---|
| submit | `POST /:id/submit` | created → verify | — |
| verify | `POST /:id/verify` | verify → approve | — |
| approve | `POST /:id/approve` | approve → wait | `409 SURVEY_REQUIRED` |
| complete | `POST /:id/complete` | wait → completed | `422 REPORT_INCOMPLETE`, `422 ATTACHMENT_REQUIRED` |
| return | `POST /:id/return` | verify/approve/wait → created | — |
| cancel | `POST /:id/cancel` | ใด ๆ ที่ยังไม่จบ → cancel | — |
| convert | `POST /:id/convert` | planned → created (ได้เลข job_no) | — |

**7.1** เดินเส้นปกติ (เคสนี้ต้องผ่าน)

```bash
POST /api/v1/job-orders/:id/submit     # 200 status=verify
POST /api/v1/job-orders/:id/verify     # 200 status=approve
POST /api/v1/job-orders/:id/approve    # 200 status=wait   ← ถ้าเรือ survey_required ต้องผ่าน §7.3 ก่อน
```

**7.2** เดินผิดลำดับ (ต้องโดน)

| ทำ | คาดว่า |
|---|---|
| `POST /:id/complete` ตอน status=created | `409 INVALID_TRANSITION` |
| `POST /:id/verify` ซ้ำตอน status=approve | `409 INVALID_TRANSITION` |
| `POST /:id/submit` ใบที่ completed แล้ว | `409 INVALID_TRANSITION` |

**7.3** survey gate + waiver (หัวใจของ process เดิม)

```
ใบ installation + เรือ survey_required=true
        │
        ├─ มี survey ที่ completed ในเรือลำนี้? ──yes──► approve ผ่าน
        └─ no ──► 409 SURVEY_REQUIRED
                     │
                     └─ ยื่น waiver ──► 201 ──► approve ผ่าน
```

```bash
POST /api/v1/job-orders/:id/approve   # → 409 SURVEY_REQUIRED
POST /api/v1/job-orders/:id/waivers {"rule":"installation_requires_survey","reason":"ลูกค้ายืนยัน"}  # → 201
POST /api/v1/job-orders/:id/approve   # → 200
```

**7.4** ตีกลับ (return) — ใบกลับไป `created`, `return_count` +1, ต้อง submit ใหม่

**7.5** plan → job: ใบที่สร้างด้วย `POST /api/v1/vessels/:id/plans` จะอยู่ `planned` และยังไม่มี `job_no`
→ `POST /:id/convert` ถึงจะได้เลขใบงานและเริ่มที่ `created`

---

## §8 ปฏิทิน / เลื่อนนัด (module `job_order`)

```
GET /api/v1/job-orders/calendar?from=YYYY-MM-DD&to=YYYY-MM-DD[&vessel_id=]
   │
   └─ 200 [ { id, job_no|null, plan_no|null, is_plan, status, work_type,
              due_date, end_date, vessel_id, vessel_name, project_code, group_name } ]
        is_plan=true → chip เส้นประ (planned, ยังไม่มีเลขใบงาน)

PUT /api/v1/job-orders/:id/schedule {"due_date","end_date","override_suspension"?}
   │
   ├─ เรือถูกระงับ + ไม่ส่ง override_suspension → 409 VESSEL_SUSPENDED
   └─ 200 (อัปเดตวันนัด + ลง history)
```

**ตรวจ:** หลัง `PUT schedule` ให้เรียก `GET /:id` แล้วดู `history[]` ต้องมีรายการเลื่อนนัด

---

## §9 วัสดุ + ต้นทุน (module `job_order` → ตัดสต็อกจริงในคลัง)

```
POST /api/v1/job-orders/:id/materials
{ warehouse_id, items:[{sku_id, quantity}], reason?, notes? }
  Idempotency-Key: <unique>          ← ส่งซ้ำ = ไม่ตัดซ้ำ
        │
        ├─ ใบ completed/cancel → 400
        ├─ สต็อกไม่พอ (บรรทัดใดก็ได้) → 409 INSUFFICIENT_STOCK (ไม่ตัดเลยสักบรรทัด)
        └─ 201 { issued_total, returned_total, net_total, issued_cost, returned_cost, net_cost, materials[] }
                  │
                  └─ ledger: ServiceJobIssue / reference = SERVICE_JOB/:job_id
                     unit_cost = ราคามาตรฐาน SKU **ตอนเบิก** (snapshot)
```

**9.1** เคสคำนวณ (ต้องได้เลขนี้เป๊ะ)

| ขั้น | ค่า |
|---|---|
| ตั้ง `standard_cost = 12.5` | — |
| เบิก 3 ชิ้น | `issued_total = 3`, `net_total = 3` |
| คืน 1 ชิ้น | `returned_total = 1`, `net_total = 2` |
| ต้นทุน | `net_cost = 2 × 12.5 = 25` |

```bash
POST /api/v1/job-orders/:id/materials         {"warehouse_id":"$WH","items":[{"sku_id":"$SKU","quantity":3}],"reason":"issue"}  # 201
POST /api/v1/job-orders/:id/materials/returns {"warehouse_id":"$WH","items":[{"sku_id":"$SKU","quantity":1}],"reason":"return"} # 201
GET  /api/v1/job-orders/:id                    # materials.net_total=2, materials.net_cost=25
```

**9.2** ต้องโดน

| ทำ | คาดว่า |
|---|---|
| เบิกเกินยอดคงเหลือ | `409 INSUFFICIENT_STOCK` + ยอดไม่ขยับ |
| คืนเกินที่เบิก (เบิก 3 คืน 4) | `400` (ตรวจจาก ledger ของใบนั้น) |
| เบิกจากใบ `completed` | `400` |
| ส่ง `Idempotency-Key` เดิมซ้ำ | ผลเดิม (ไม่ตัดสต็อกรอบสอง) |

---

## §10 รายงานผล + ไฟล์แนบ (module `job_order`)

```
GET  /api/v1/report-templates                       → 5 ชุด (cctv/…/atp_survey/atp_installation)
PUT  /api/v1/job-orders/:id/report
     { template_key, header:{}, answers:{}, customer_remark?, customer_comment? }
        │  ค่าที่ไม่ใช่ enum ที่อนุญาต (pass|fail|…) → 400
        └─ 200 status=draft
POST /api/v1/job-orders/:id/report/submit { signed_by }
        │  ยังกรอกไม่ครบ → 422 REPORT_INCOMPLETE (บอก missing[])
        └─ 200 status=submitted
POST /api/v1/job-orders/:id/attachments  (multipart: kind=report, file=@x.pdf)  → 201
POST /api/v1/job-orders/:id/complete
        ├─ report ยัง draft   → 422 REPORT_INCOMPLETE
        ├─ ไม่มีไฟล์แนบ        → 422 ATTACHMENT_REQUIRED
        └─ 200 status=completed
```

**10.1** ลำดับที่ต้องเห็น (ข้ามไม่ได้)

| ขั้น | สถานะ report | complete ได้ไหม |
|---|---|---|
| ยังไม่สร้าง report | — | ❌ `422 REPORT_INCOMPLETE` |
| `PUT report` บางส่วน | draft | ❌ `422 REPORT_INCOMPLETE` |
| `PUT report` ครบ + ยังไม่ submit | draft | ❌ `422 REPORT_INCOMPLETE` |
| `submit` แล้ว + **ไม่มี** ไฟล์แนบ | submitted | ❌ `422 ATTACHMENT_REQUIRED` |
| `submit` แล้ว + มีไฟล์แนบ | submitted | ✅ `200 completed` |

**10.2** submit ซ้ำ → `409 REPORT_ALREADY_SUBMITTED`

---

## §11 Serial Number เต็มวงจร (คลัง = inventory, job = เรียกใช้)

```
                 ┌──────────── purchase: รับของ (GR) ─────────────┐
                 │ POST /api/v1/purchase/receipts                 │
                 │ line_items[].serial_numbers[] = ["SN-001",…]   │
                 │   จำนวน SN ≠ received_quantity → 400           │
                 │   SN ซ้ำในใบเดียว              → 400           │
                 │   SN ถูกใช้อยู่ (ไม่ in_stock/returned) → 400   │
                 └───────────────────┬────────────────────────────┘
                                     ▼
                              sku_serials = in_stock (+ warehouse_id)
                                     │
              ┌──────────────────────┼───────────────────────┐
              ▼                      ▼                       ▼
   assign(vessel,job)        write-off(damaged)      return(warehouse)
        → issued                  → damaged               → returned
              │
              ▼   ปิดงาน (complete) → ทะเบียนอุปกรณ์บนเรือติดตั้งให้เอง
          installed (vessel_id + installed_at)
```

**11.1** รับของพร้อม SN

```bash
POST /api/v1/purchase/receipts
{"warehouse_id":"$WH","received_by":"admin",
 "line_items":[{"sku_id":"$SKU","received_quantity":2,"serial_numbers":["SN-A","SN-B"]}]}   # → 201
psql "$DATABASE_URL" -c "SELECT serial_number,status,warehouse_id FROM sku_serials WHERE serial_number IN ('SN-A','SN-B');"
# ต้องได้ 2 แถว status=in_stock
```

**11.2** ต้องโดน

| ทำ | คาดว่า |
|---|---|
| `received_quantity: 2` แต่ส่ง SN 1 ตัว | `400 VALIDATION_ERROR` |
| ส่ง `["SN-A","SN-A"]` | `400` (SN ซ้ำในใบเดียว) |
| รับ `SN-A` อีกครั้งตอนที่มัน `issued` | `400` (ไม่ว่าง) |
| รับ `SN-A` ตอนที่มัน `returned` | `201` (กลับเข้า in_stock ได้) |

**11.3** เบิก → ติดตั้ง → คืน (ทำผ่าน API คลัง + ใบงาน)

```bash
POST /api/v1/serials/:id/assign {"vessel_id":"$VESSEL","job_id":"$JOB"}   # 200 status=issued
POST /api/v1/serials/:id/return {"warehouse_id":"$WH"}                    # 200 status=returned
POST /api/v1/serials/:id/write-off {"reason":"expired"}                   # 200 status=expired
```

**11.4** ตรวจว่า "ปิดงานแล้วอุปกรณ์ขึ้นทะเบียนเรือ" (F4 + รอบ 21)

```bash
# ใบงานมี equipment ที่ action=install + serial_number
POST /api/v1/job-orders/:id/complete
GET  /api/v1/vessels/$VESSEL/equipment
# ต้องเห็น serial นั้น status=installed + job_id = ใบที่ปิด
```

---

## §12 ตัดจำหน่ายของในคลัง (write-off, module `inventory`)

```
POST /api/v1/inventory/write-off { sku_id, warehouse_id, quantity, reason, notes? }
        │
        ├─ quantity ≤ 0 → 400
        ├─ reason ∉ {expired,damaged,scrap,lost} → 400
        ├─ ยอดไม่พอ → 409 INSUFFICIENT_STOCK
        └─ 201 { inventory, message }
              ledger: transaction_type=WriteOff, prefix WO,
                      location_type = EXPIRED (expired) | SCRAP (damaged/scrap/lost)
```

**ตรวจ:** `GET /api/v1/inventory/transactions?transaction_type=WriteOff` → ต้องเห็นรายการใหม่ + `inventory_levels` ลดลงตามจำนวน

---

## §13 Recurrence — PM รายเดือน

```
สร้างใบ PM (planned) ──► เดินจนถึง wait ──► complete
   due_date, recurrence_rule=monthly, recurrence_until=+6 เดือน
                                   │
                                   ▼
                    สร้างใบใหม่ status=planned อัตโนมัติ
                    (คัดลอก products / assignments / port / contact / remark)
                    recurrence_parent_id = ใบที่ปิด
                    due_date = รอบถัดไป (clamp fin เดือน เช่น 31 → 30/28)
```

```bash
POST /api/v1/vessels/:id/job-orders {"work_type":"preventive_maintenance","recurrence_rule":"monthly","recurrence_until":"2025-09-01", ...}
POST /api/v1/job-orders/:id/submit ; /verify ; /approve ; report ; /report/submit ; attachments ; /complete
GET  /api/v1/job-orders?project_id=$PROJECT&include_plans=true
# ต้องเห็นใบใหม่ status=planned, recurrence_parent_id = ใบที่ปิด
```

**ต้องโดน:** `recurrence_rule:"every_week"` → `400 VALIDATION_ERROR`

---

## §14 ระงับบริการระดับเรือ (suspension)

```
POST /api/v1/vessels/:id/suspensions {"from_date","reason"}  → 201
        │
        ├─ สร้างใบใหม่ของเรือนี้            → 409 VESSEL_SUSPENDED
        ├─ สร้างพร้อม override_suspension:true → 201
        └─ เลื่อนนัด (schedule) ของเรือนี้   → 409 (ถ้าไม่ส่ง override_suspension)
```

> ทำ suspension **หลัง** จบ §7 (ไม่งั้นใบงานใน §6–§13 จะสร้างไม่ได้)

---

## §15 แจ้งเตือน

```
ทุกครั้งที่ใบงานขยับขั้น → INSERT notifications (recipient_user_id = ผู้ที่ควรรู้ ไม่ใช่ผู้ทำรายการ)
        │
GET  /api/v1/job-orders/notifications        → { unread, data:[…] }
POST /api/v1/job-orders/notifications/:id/read → 204 (unread ลด 1)
```

**ทดสอบแยกผู้รับ (สำคัญ — เคยพังเงียบมาก่อน)**

| ขั้น | คาดว่า |
|---|---|
| `admin` ปิดงาน 1 ใบ | — |
| login `hrm_mgr` → `GET /notifications` | `unread ≥ 1` |
| `hrm_mgr` อ่าน 1 แถว | `204` แล้ว `unread` ลด 1 |
| `admin` → `GET /notifications` | `unread = 0` (ผู้ทำรายการไม่ได้รับของตัวเอง) |

---

## §16 ตารางสิทธิ์ (ทดสอบสั้น ๆ 8 บรรทัด)

| endpoint | admin | inv_mgr | hrm_mgr | readonly |
|---|---|---|---|---|
| `GET /api/v1/inventory` | ✅ | ✅ | 403 | ✅ |
| `GET /api/v1/serials` | ✅ | ✅ | 403 | ✅ |
| `POST /api/v1/serials` | ✅ | ✅ | 403 | 403 |
| `POST /api/v1/inventory/write-off` | ✅ | ✅ | 403 | 403 |
| `GET /api/v1/job-orders/tree` | ✅ | 403 | ✅ | ✅ |
| `POST /api/v1/job-orders/:id/submit` | ✅ | 403 | ✅ | 403 |
| `GET /api/v1/ports` | ✅ | 403 | ✅ | ✅ |
| `GET /api/users` | ✅ | 403 | 403 | 403 |

> ถ้าช่องไหนไม่ตรงตาราง = ปัญหาสิทธิ์ (ของจริงคือ `src/auth.rs` → `module_for_path`)

---

## §17 ช่องที่ยังไม่ทำ — เจอแล้วไม่ใช่บั๊กใหม่

| # | เรื่อง | อาการที่จะเจอ | สถานะ |
|---|---|---|---|
| 1 | พิมพ์เอกสาร/PDF (print_job, print_report, ATP, …) | ไม่มีปุ่ม/ไม่มี endpoint | ❌ ยังไม่ทำ |
| 2 | migrate ข้อมูลเก่า (`tbl_service` 68 ใบ → `service_jobs`) | ใบงานเก่าไม่โผล่ | ❌ ยังไม่ทำ |
| 3 | ลบ master data ที่ถูกอ้างอยู่ | `DELETE /products/:code` ตอบ `204` แล้วใบงานยังอ้าง code เดิม (ข้อมูลค้าง) | ⚠️ ยังไม่มี guard |
| 4 | `service_products` ↔ `skus` | product บนใบงานไม่ผูกกับ SKU → roll-up ต้นทุนราย product ไม่ได้ | ⚠️ ยังไม่ผูก |
| 5 | smoke ครอบ write-off / GR serial | สคริปต์ยังไม่ทดสอบ 2 path นี้ (ต้องมือเปล่าตาม §11–§12) | ⚠️ ยังไม่มี |
| 6 | ทดสอบคลิก UI บนเบราว์เซอร์จริง | sandbox ไม่มี Chromium — UI ผ่านแค่ `tsc`/`build` | ⚠️ ยังไม่ได้คลิก |
| 7 | `vessels.company_id ON DELETE CASCADE` | ถ้าวันหลังเพิ่ม endpoint ลบบริษัท จะลบเรือ/ใบงานทั้งสาย | ⚠️ ต้องเปลี่ยนเป็น RESTRICT |

---

## ภาคผนวก A — ลำดับที่แนะนำให้เดินรวดเดียว (sanity run ~20 นาที)

```
§1 seed ─► §2 login admin ─► §3.2 province+port ─► §5.1-5.4 group/company/vessel/project
   ─► §3.4 contact ─► §4.1-4.3 warehouse/sku/stock/cost ─► §6 สร้างใบงาน
   ─► §7.1 เดินสถานะ ─► §9 เบิก 3 คืน 1 ─► §10 report+ไฟล์แนบ ─► §10 complete
   ─► §11.1 รับของพร้อม SN ─► §11.3 assign/return ─► §12 write-off
   ─► §13 PM monthly ─► §14 suspension ─► §15 notifications ─► §16 สิทธิ์
```

## ภาคผนวก B — อาการ → สาเหตุที่เป็นไปได้

| อาการ | เช็คก่อน |
|---|---|
| `401` ทุกครั้ง | `JWT_SECRET` เปลี่ยนหลัง API start → token เก่าใช้ไม่ได้ |
| `403` ทั้งที่ควรผ่าน | `modules[]` ของ user (JWT ออกตอน login — แก้ DB แล้วต้อง login ใหม่) |
| `500` ตอนสร้างเอกสาร | เลขเอกสารชนกัน (purchase ใช้ `rand`) — ดู log API |
| `409 VESSEL_SUSPENDED` ทั้งที่ไม่ได้ระงับ | มี `vessel_suspensions` ที่ยังไม่สิ้นสุด — `GET /api/v1/vessels/:id/suspensions` |
| `422 REPORT_INCOMPLETE` ทั้งที่กรอกครบ | template ที่เลือกมี field บังคับมากกว่าที่กรอก — ดู `missing[]` ใน body |
| `net_cost` ไม่ตรงที่คิด | ราคา SKU ถูกแก้หลังเบิก — ต้นทุนใช้ snapshot ตอนเบิก ไม่ใช่ราคาปัจจุบัน |
